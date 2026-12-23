#!/usr/bin/env python3
"""When do the Vox key weight messages really leave the ARM, and how much work precedes them.

Runs real firmware key events (UART2 MIDI) on the `arm_zone_capture` rig with the Vox model.

* `sweep`   message ticks for 60 arrival phases of the key against the free-running tick grid
            (the MIDI parser runs every 4 ticks, the Vox weight drain every 30);
* `profile` guest instructions from the parser pickup to each message group, with a new timer
            interrupt injected every `--budget` instructions even while the handler is busy
            (chords and layers);
* `idle`    instruction cost of the timer handler with no key event (dual Vox);
* `lists`   the periodic lists the software timer function serves, who serves each and how often,
            and the tick gaps of the Vox weight drain.

    uv run --with unicorn --with capstone python tools/arm_vox_timing.py sweep \\
        target/fw_unpacked/bank0_CODE.bin target/fw_unpacked/bank0_SRAM.bin \\
        --cache target/keydown.snap

Only ticks and instruction counts are printed (no firmware bytes).
"""

from __future__ import annotations

import argparse
import json
import sys
from collections import Counter
from pathlib import Path

#: VERIFIED (run): DSP memory words of the four weight records (engine A and B). `sweep` fails
#: unless the four messages of a default key land in this window.
ROW_BASE, ROW_SPAN = 0x95E46, 4 * 96
#: The keys `profile` and `idle` press, in order (a choice, not firmware).
NOTES = (60, 64, 67, 72, 48, 52, 55, 76, 79, 84)
# Entry points (OS v1.66).
#: VERIFIED (run, `profile`): where the parser picks a key up and the two posts of a note; the
#: printed pickup to first message count (3,037) starts at them.
PARSER_HOOK = 0x800015A8
NOTE_POSTS = (0xC0085630, 0xC00855B8)
#: EMPIRICAL: the Vox key handler, from the listing; recorded as an event and not used by a result.
VOX_KEY = 0xC0225D78
#: VERIFIED (run, `lists`): the periodic list service, the weight drain, and the return address in
#: the timer handler's call of the service (any other return address is the main loop).
LIST_SERVICE, DRAIN = 0x8000030C, 0xC022430C
ISR_RETURN = 0x80000A38


def group_gaps(rows: list[list[tuple[int, int]]]) -> dict[str, dict[int, int]]:
    """Histograms over phases of a four message key: first group tick, then the two gaps.

    Each row is `[(tick, messages), ...]`; a gap of 0 means two groups left on the same tick.
    """
    first: Counter[int] = Counter()
    second: Counter[int] = Counter()
    third: Counter[int] = Counter()
    for row in rows:
        ticks = [t for t, n in row for _ in range(n)]
        if len(ticks) != 4:
            raise ValueError(f"expected the 4 messages of the default drawbars, got {row}")
        first[ticks[0]] += 1
        second[ticks[1] - ticks[0]] += 1
        third[ticks[3] - ticks[1]] += 1
    return {"t1": dict(first), "t2_minus_t1": dict(second), "t3_minus_t2": dict(third)}


def common_gap(ticks: list[int]) -> int:
    """The most frequent non zero distance between successive call ticks (0 with fewer than two)."""
    gaps = Counter(b - a for a, b in zip(ticks, ticks[1:], strict=False) if b != a)
    return gaps.most_common(1)[0][0] if gaps else 0


def list_entries(read32, obj: int) -> list[dict[str, object]]:
    """The entries of the periodic list object `obj` (count at `obj`, entries from `obj + 8`)."""
    import arm_tick_probe as tp

    words = [
        [read32(obj + 8 + tp.ENTRY_STRIDE * i + 4 * k) for k in range(10)]
        for i in range(read32(obj))
    ]
    return [
        {"id": r["id"], "fn": f"{r['fn']:#x}", "period_ticks": r["period_ticks"], "mode": r["mode"]}
        for r in tp.periodic_rows(words, 24_000.0)
    ]


def lists_report(setup, budget: int, ticks: int) -> dict[str, object]:  # pragma: no cover
    """Run `ticks` timer interrupts and report every periodic list served and the drain gaps."""
    from unicorn import UC_HOOK_CODE

    run, emu = Run(setup, budget, count=False), setup.emu
    calls: dict[tuple[int, str], list[int]] = {}
    drain: list[int] = []

    def service(_uc, _a, _sz, _u) -> None:  # noqa: ANN001
        caller = "timer interrupt" if emu.reg(14) == ISR_RETURN else "main loop"
        calls.setdefault((emu.reg(0), caller), []).append(run.tick)

    emu.uc.hook_add(UC_HOOK_CODE, service, begin=LIST_SERVICE, end=LIST_SERVICE)
    emu.uc.hook_add(UC_HOOK_CODE, lambda *_: drain.append(run.tick), begin=DRAIN, end=DRAIN)
    for _ in range(ticks):
        run.step()
    return {
        "lists": [
            {
                "served_by": caller,
                "every_ticks": common_gap(at),
                "entries": list_entries(emu.read32, obj),
            }
            for (obj, caller), at in calls.items()
        ],
        "drain_every_ticks": common_gap(drain),
    }


def microseconds(insns: int, cpi: float, mhz: float = 456.0) -> float:
    """Time of `insns` instructions at `cpi` cycles each."""
    return insns * cpi / mhz


class Run:  # pragma: no cover - needs unicorn and the firmware
    def __init__(self, setup, budget: int, count: bool) -> None:
        import arm_emu as ae
        from unicorn import UC_HOOK_CODE, UC_HOOK_MEM_WRITE

        self.s, self.emu, self.budget, self.ae = setup, setup.emu, budget, ae
        self.n = self.tick = self.nested = 0
        self.next_at = budget
        self.events: list[tuple[int, int]] = []
        self.port: list[tuple[int, int]] = []
        self.count = count
        self.hooks: list[int] = []
        if count:

            def code(_uc, a, _sz, _u) -> None:  # noqa: ANN001
                self.n += 1
                if a in (PARSER_HOOK, VOX_KEY, *NOTE_POSTS):
                    self.events.append((self.n, a))

            self.hooks.append(self.emu.uc.hook_add(UC_HOOK_CODE, code))

        def write(_uc, _acc, _a, _sz, _v, _u) -> None:  # noqa: ANN001
            self.port.append((self.n, self.tick))

        hook = self.emu.uc.hook_add(
            UC_HOOK_MEM_WRITE, write, begin=ae.FAKE_BASE, end=ae.FAKE_BASE + ae.FAKE_SIZE - 1
        )
        self.hooks.append(hook)

    def close(self) -> None:
        """Removes this recorder's hooks (`Setup.reset` keeps them installed)."""
        for hook in self.hooks:
            self.emu.uc.hook_del(hook)
        self.hooks.clear()

    def handler(self, irq: int, nest: bool) -> None:
        """Run an interrupt handler; with `nest`, a tick edge inside it injects a nested one."""
        import arm_steady as ast

        emu, end = self.emu, self.ae.SENTINEL
        cpsr_id = emu._u.arm_const.UC_ARM_REG_CPSR
        saved, cpsr = [emu.reg(i) for i in range(16)], emu.uc.reg_read(cpsr_id)
        pc = emu.read32(ast.IRQ_TABLE + 4 * irq)
        emu.set_reg(13, (saved[13] - 0x800) & ~7)
        emu.set_reg(14, end)
        while pc != end:
            room = max(self.next_at - self.n, 1) if nest else 5_000_000
            emu.uc.emu_start(pc, end, count=room)
            pc = emu.reg(15)
            if pc != end and nest and self.n >= self.next_at:
                self.nested += 1
                self.tick += 1
                self.next_at += self.budget
                ast.inject_irq(emu, ast.TIMER_IRQ)
        for i, value in enumerate(saved):
            emu.set_reg(i, value)
        emu.uc.reg_write(cpsr_id, cpsr)

    def step(self) -> None:
        """Main loop up to the next tick edge, then the timer handler."""
        import arm_steady as ast

        emu = self.emu
        if self.count:
            rest = self.next_at - self.n
        else:
            rest = self.budget
        if rest > 0:
            _pc, _n, err = ast.run_until(emu, None, rest, pc=emu.reg(15), chunk=rest)
            if err:
                raise RuntimeError(err)
        self.tick += 1
        self.next_at += self.budget
        self.handler(ast.TIMER_IRQ, nest=self.count)

    def key(self, notes: tuple[int, ...], off: bool, ticks: int):
        """Send one event; `(rows of (tick, count), rows of (insn, tick), pickup insn, sent)`."""
        import arm_keydown as kd

        self.emu.clear_messages()
        self.port.clear()
        start, i0 = self.tick, len(self.events)
        data = b"".join(kd.note_off(n) if off else kd.note_on(n, 100) for n in notes)
        self.s.rig.uart.queue.extend(data)
        self.handler(kd.UART2_IRQ, nest=False)
        sent = self.n
        for _ in range(ticks):
            self.step()
        stores, pend = [], {}
        for (port, value, _pc), mark in zip(self.emu.port_writes, self.port, strict=True):
            if not self.ae.PORT2_BASE <= port < self.ae.PORT2_BASE + 0x50:
                continue
            comm = (port - self.ae.PORT2_BASE) // 0x10
            buf = pend.setdefault(port, [])
            buf.append(value)
            if len(buf) == (3 if self.emu.pad[comm] else 2):
                msg = self.ae.Message(2, comm, buf[0], buf[-1])
                buf.clear()
                if msg.chip == "PNO" and msg.core == 1 and 0 <= msg.dm_word - ROW_BASE < ROW_SPAN:
                    stores.append((mark[0], mark[1] - start))
        ev = self.events[i0:]
        post = next((t for t, a in ev if a in NOTE_POSTS), 0)
        pickup = max((t for t, a in ev if a == PARSER_HOOK and t < post), default=0)
        return sorted(Counter(t for _n, t in stores).items()), stores, pickup, sent


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - needs firmware
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("command", choices=["sweep", "profile", "idle", "lists"])
    ap.add_argument("image", type=Path)
    ap.add_argument("sram", type=Path)
    ap.add_argument("--cache", type=Path)
    ap.add_argument("--budget", type=int, default=19_000)
    ap.add_argument("--keys", type=int, default=1)
    ap.add_argument("--layers", type=int, nargs="*", default=[0])
    ap.add_argument("--organs", type=int, nargs="*", default=[0])
    ap.add_argument("--ticks", type=int, default=0, help="ticks after the event (idle: total)")
    ns = ap.parse_args(argv)
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import arm_steady as ast
    import arm_zone_capture as zc
    from unicorn import UC_HOOK_CODE

    setup = zc.prepare(ns.image, ns.sram, ns.cache)
    setup.keep(set(ns.layers))
    for organ in ns.organs:
        zc.install_organ_model(setup, 1, organ)
    setup.freeze()
    setup.reset()
    notes = NOTES[: ns.keys]
    if ns.command == "sweep":
        on, off = [], []
        for phase in range(60):
            setup.reset()
            run = Run(setup, ns.budget, count=False)
            for _ in range(phase):
                run.step()
            on.append(run.key(notes, False, ns.ticks or 75)[0])
            off.append(run.key(notes, True, ns.ticks or 75)[0])
            run.close()
        print(json.dumps({"on": group_gaps(on), "off": group_gaps(off)}, sort_keys=True))
    elif ns.command == "lists":
        print(json.dumps(lists_report(setup, ns.budget, ns.ticks or 600)))
    elif ns.command == "profile":
        run = Run(setup, ns.budget, count=True)
        for label, off_event in (("on", False), ("off", True)):
            nested = run.nested
            _rows, stores, pickup, _sent = run.key(notes, off_event, ns.ticks or 110)
            groups: dict[int, list[int]] = {}
            for n, t in stores:
                groups.setdefault(t, []).append(n - pickup)
            out = {
                "event": label,
                "tick_n_first_last": [[t, len(v), v[0], v[-1]] for t, v in sorted(groups.items())],
                "nested_ticks": run.nested - nested,
            }
            print(json.dumps(out))
    else:
        emu, total, costs = setup.emu, [0], []

        def code(_uc, _a, _sz, _u) -> None:  # noqa: ANN001
            total[0] += 1

        for _ in range(ns.ticks or 6000):
            ast.run_until(emu, None, 2000, pc=emu.reg(15), chunk=2000)
            hook = emu.uc.hook_add(UC_HOOK_CODE, code)
            total[0] = 0
            ast.inject_irq(emu, ast.TIMER_IRQ)
            emu.uc.hook_del(hook)
            costs.append(total[0])
        costs.sort()
        k = len(costs)
        print(
            json.dumps(
                {"ticks": k, "median": costs[k // 2], "p99": costs[k * 99 // 100], "max": costs[-1]}
            )
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())

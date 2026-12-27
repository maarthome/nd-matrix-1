#!/usr/bin/env python3
"""The arpeggiator's late first key: which modes play the grid step a first key just missed.

The pattern listener `0xC0123A18` stores a deadline, "now + 240" ticks of the 24 kHz counter, at
every note-on step. The key-add routine `0xC01DCD04` calls the step selector at once when the
first key of an empty chord arrives before that deadline. This tool presses a key a chosen time
after a step on the booted firmware and reports whether that call happens, per arpeggiator setup.
See `docs/research/arp-late-key.md`.

    uv run --with unicorn python tools/arm_arp_late_key.py CODE SRAM \
        --eeprom target/oled/eeprom.bin --program PROGRAM.ns4p [--only NAME]

v1.66 only: `KEY_ADD` and `LATE_SELECT_RETURN` are not in the v1.66 to v1.68 address table, so
`arm_layout.bind` would not move them (on v1.68 they are `0xC01DCC40` and `0xC01DCDA0`, read from
the listing). Only numbers are printed. The image and the program stay local (D20, D128).
"""

from __future__ import annotations

import argparse
from pathlib import Path

LISTENER = 0xC0123A18  # VERIFIED (listing): `listener(obj, event)`, event = (type, index)
KEY_ADD = 0xC01DCD04  # VERIFIED (listing): the key-add method of the arpeggiator object
LATE_SELECT_RETURN = 0xC01DCE64  # VERIFIED (run): return address of the late path's selector call
OBJECT_AT = 0xA0  # VERIFIED (listing): the arpeggiator object of a listener
DEADLINE_AT = 0x38  # VERIFIED (listing): 64-bit deadline in the object
FLAG_OFFSETS = {"poly": 0x28, "plays": 0x30}
TICKS_PER_MS = 24  # VERIFIED (D130)

BASE = ["A.run=1", "A.mode=0", "A.mst_clk=0", "A.kb_sync=0", "A.rate=100", "A.direction=0"]
# name -> (patches on top of BASE, keys sent in one burst)
SETUPS: dict[str, tuple[list[str], tuple[int, ...]]] = {
    "up": ([], (60,)),
    "down": (["A.direction=1"], (60,)),
    "updown": (["A.direction=2"], (60,)),
    "random": (["A.direction=3"], (60,)),
    "up-chord": ([], (60, 64, 67)),
    "poly": (["A.mode=1"], (60, 64, 67)),
    "gate": (["A.mode=2"], (60,)),
    "pattern": (["A.pattern_on=1", "A.length=6", "A.gate=0xF0C"], (60,)),
    "kb-sync": (["A.kb_sync=1"], (60,)),
    "master-clock": (["A.mst_clk=1"], (60,)),
}
# milliseconds after a grid step
DELAYS_MS = (2.0, 8.0, 9.5, 10.5, 12.0, 20.0)


def patches(name: str) -> list[str]:
    """`BASE` with the setup's own patches replacing the fields they name."""
    extra = SETUPS[name][0]
    named = {p.split("=")[0] for p in extra}
    return [p for p in BASE if p.split("=")[0] not in named] + extra


def summarize(rows: list[dict]) -> str:
    """One line per setup: the delays that played the missed step and those that did not."""
    out = []
    for name in dict.fromkeys(r["setup"] for r in rows):
        mine = [r for r in rows if r["setup"] == name]
        late = [r["delay_ms"] for r in mine if r["late"]]
        wait = [r["delay_ms"] for r in mine if not r["late"]]
        out.append(f"{name}: plays at once {late}, waits {wait}")
    return "\n".join(out)


def run_setup(ns, name: str) -> list[dict]:  # noqa: ANN001  # pragma: no cover - needs firmware
    import arm_arp_events as ev
    import arm_arp_select as sel
    import arm_keydown as kd
    import arm_steady as ast
    import arm_sy_voice as sv

    ns.tempo = 120.0
    emu, rig, rec, _rows = sel.boot(ns, patches(name))
    steps: list[tuple[int, int]] = []  # (time, object) of every note-on step
    late: list[int] = []
    added: list[int] = []

    def on_listener(_uc, _a, _s, _u) -> None:  # noqa: ANN001
        if emu.read32(emu.reg(1)) == 1:
            steps.append((rec.now(), emu.read32(emu.reg(0) + OBJECT_AT)))

    def on_key_add(_uc, _a, _s, _u) -> None:  # noqa: ANN001
        added.append(rec.now())

    def on_late(_uc, _a, _s, _u) -> None:  # noqa: ANN001
        late.append(rec.now())

    hooks = ((LISTENER, on_listener), (KEY_ADD, on_key_add), (LATE_SELECT_RETURN, on_late))
    for pc, fn in hooks:
        emu.uc.hook_add(emu._u.UC_HOOK_CODE, fn, begin=pc, end=pc)

    def run(ticks: int) -> None:
        for _ in range(ticks):
            ast.run_ticking(emu, ev.INSNS_PER_TICK, per_tick=ev.INSNS_PER_TICK)
            sv.pump(emu)

    def next_step() -> int:
        seen = len(steps)
        for _ in range(48_000):
            run(1)
            if len(steps) > seen:
                return steps[-1][0]
        raise RuntimeError(f"{name}: no grid step in 2 s")

    rec.restart_masters()
    run(24 * 300)
    rows = []
    keys = SETUPS[name][1]
    for delay in DELAYS_MS:
        start = next_step()
        period = next_step() - start
        start += period
        # the MIDI bytes take about 1 ms a message at 31,250 baud: send early by that much
        while rec.now() < start + int((delay - 1.0) * TICKS_PER_MS):
            run(1)
        late.clear()
        added.clear()
        for key in keys:
            rig.send(kd.note_on(key, 100))
        run(24 * 4 * len(keys))
        step_at, obj = max((s for s in steps if s[0] <= added[0]), default=(0, 0))
        rows.append(
            {
                "setup": name,
                "asked_ms": delay,
                "delay_ms": round((added[0] - step_at) / TICKS_PER_MS, 2),
                "late": bool(late),
                **{k: emu.read_bytes(obj + o, 1)[0] for k, o in FLAG_OFFSETS.items()},
                "deadline_ms": round(
                    (emu.read32(obj + DEADLINE_AT) - (step_at & 0xFFFFFFFF)) / TICKS_PER_MS, 2
                ),
                "period_ms": round(period / TICKS_PER_MS, 2),
            }
        )
        print(" ".join(f"{k}={v}" for k, v in rows[-1].items()), flush=True)
        for key in keys:
            rig.send(kd.note_off(key))
        run(24 * 200)
    return rows


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - needs the local firmware
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("image", type=Path)
    ap.add_argument("sram", type=Path)
    ap.add_argument("--eeprom", type=Path, required=True)
    ap.add_argument("--program", type=Path, required=True)
    ap.add_argument("--only", nargs="*", choices=list(SETUPS))
    ns = ap.parse_args(argv)
    rows = []
    for name in ns.only or SETUPS:
        rows += run_setup(ns, name)
    print(summarize(rows))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

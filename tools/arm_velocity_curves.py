#!/usr/bin/env python3
"""ARM check of the Aux KB and Extern velocity curves (OS v1.66, D1307).

Sets Aux KB "Keyboard Curve" and Extern A "Keyboard Velocity" through the real menus, sends all 127
velocities through the firmware MIDI parser on the global channel and on the Aux channel, and
compares the internal velocity and the Extern MIDI-out velocity with the laws of
`docs/research/system-velocity-curves.md` s3, evaluated on the tables of the same image:

    r8 = C_k[v]   (k = 6 global; 6, 2, 1 for Aux Soft, Medium, Hard)
    out = T_j[C_6[v]]   (j = 1, 2, 3 for Extern Soft, Medium, Hard)

    uv run --with unicorn --with capstone python tools/arm_velocity_curves.py \\
        target/fw_unpacked/bank0_CODE.bin target/fw_unpacked/bank0_SRAM.bin \\
        --cache target/velocity-curves.snap

Exit status 1 when a row is not 127 of 127. The addresses are OS v1.66 literals. Only counts and
velocities are printed, never firmware tables.
"""

from __future__ import annotations

import argparse
import struct
import sys
from pathlib import Path

#: `bank0_CODE` offsets (OS v1.66) of the 9 curves of 128 `s16` and of the 1024-byte tables.
CURVES_AT = 0x2B3140
TABLES_AT = 0x2B3AB8
SETTINGS = ("Soft", "Medium", "Hard")
AUX_CURVE = {"Soft": 6, "Medium": 2, "Hard": 1}
EXTERN_TABLE = {"Soft": 1, "Medium": 2, "Hard": 3}
GLOBAL_CURVE = 6
VELOCITIES = range(1, 128)
#: Note handler entry, and the instruction after `r8 = C_k[v]` (`r3` channel, `r5` `r8`).
NOTE_HANDLER = 0xC00D2040
#: The Extern note-on record store (`r3` output object, `r7` velocity).
EXTERN_NOTE_ON = 0xC01AD4D8
#: Extern A output object: `+0x20` echo, `+0x24` velocity curve.
EXTERN_A = 0x91110610
#: Menu manager whose entry 16 holds the Aux KB curve value.
AUX_MANAGER = 0x90F9DEA0
EXTERN_ENABLE_ID = 0x17A


def curve(code: bytes, k: int, v: int) -> int:
    """`C_k[v]`."""
    return struct.unpack_from("<h", code, CURVES_AT + 256 * k + 2 * v)[0]


def table(code: bytes, j: int, r8: int) -> int:
    """`T_j[r8]`."""
    return code[TABLES_AT + 1024 * j + r8]


def matches(code: bytes, setting: str, sweeps: dict) -> list[tuple[str, int]]:
    """`(row name, matching velocities of 127)` of one setting's sweeps.

    `sweeps` is `{"global" | "aux": {"r8": [...], "extern": [...]}}`, one entry per velocity, `r8`
    as an integer and `extern` as the list of velocities the Extern layer sent.
    """
    aux, glob = sweeps["aux"], sweeps["global"]
    j = EXTERN_TABLE[setting]
    return [
        ("aux r8", sum(aux["r8"][v - 1] == curve(code, AUX_CURVE[setting], v) for v in VELOCITIES)),
        ("global r8", sum(glob["r8"][v - 1] == curve(code, GLOBAL_CURVE, v) for v in VELOCITIES)),
        (
            "extern out",
            sum(
                glob["extern"][v - 1] == [table(code, j, curve(code, GLOBAL_CURVE, v))]
                for v in VELOCITIES
            ),
        ),
    ]


def run(ns: argparse.Namespace) -> int:  # pragma: no cover - drives the firmware
    import arm_edit_capture as aec
    import arm_keydown as kd
    import arm_menu_edit as me
    import arm_screens as sc
    import arm_steady as ast
    import arm_zones as az

    s = sc.Session(ns.image, ns.sram)
    emu = s.emu
    kd.install_board_present(emu)
    if ns.cache and ns.cache.exists():
        s.load_state(ns.cache.read_bytes())
    else:
        s.boot()
        ast.settle(emu)
        s.run(400)
        if ns.cache:
            ns.cache.write_bytes(s.state_bytes())
    uart = kd.Uart2().install(emu)
    emu.install_dsp_ports()

    def hook(addr, fn):
        emu.uc.hook_add(emu._u.UC_HOOK_CODE, lambda *_: fn(), begin=addr, end=addr)

    stores = az.first_stores(emu)
    az.enable_sections(emu)
    for layer in (7, 8, 9):
        aec.apply_value(emu, stores[layer].address, EXTERN_ENABLE_ID, 1, window=2_000_000)
    s.run(200)

    notes: list[int] = []
    sent: list[int] = []
    hook(NOTE_HANDLER, lambda: notes.append(emu.reg(5)))
    hook(
        EXTERN_NOTE_ON,
        lambda: sent.append(emu.reg(7)) if emu.reg(3) == EXTERN_A else None,
    )
    base = s.state_bytes()

    def choose(program, page, read, want):
        for _ in range(4):
            shown = s.press([me.PROGRAM_KEYS[program], sc.SHIFT_KEY], hold=100)
            if any("SETTINGS" in text for text in shown.strings()):
                break
        else:
            raise SystemExit(f"menu {program} did not open")
        for _ in range(page - 1):
            s.press([me.PAGE_KEY], hold=60)
        for _ in range(8):
            now = read()
            if now == want:
                return
            sc.edit(s, 1, 2 if want > now else -2)
        raise SystemExit(f"menu {program} page {page}: value {read()}, wanted {want}")

    def sweep(channel: int) -> dict:
        r8: list[int | None] = []
        out: list[list[int]] = []
        for velocity in VELOCITIES:
            notes.clear()
            sent.clear()
            uart.push(emu, kd.note_on(60, velocity, channel))
            s.run(ns.ticks)
            r8.append(notes[0] if notes else None)
            out.append(sorted(set(sent)))
            uart.push(emu, kd.note_off(60, channel))
            s.run(ns.ticks)
        return {"r8": r8, "extern": out}

    def aux_value() -> int:
        return emu.read32(emu.read32(AUX_MANAGER + 0xCC + 4 * 16) + 4)

    code = ns.image.read_bytes()
    failed = 0
    for index, setting in enumerate(SETTINGS):
        s.load_state(base)
        emu.install_dsp_ports()
        choose(4, 3, aux_value, index)  # Aux KB 3/3 Keyboard Curve
        choose(8, 1, lambda: emu.read_bytes(EXTERN_A + 0x20, 1)[0], 1)  # Extern Echo Global
        choose(8, 2, lambda: emu.read32(EXTERN_A + 0x24), index + 1)  # Extern Keyboard Velocity
        sweeps = {"global": sweep(0), "aux": sweep(15)}
        for row, count in matches(code, setting, sweeps):
            failed += count != len(VELOCITIES)
            print(f"{setting:>6} {row:>10} {count}/{len(VELOCITIES)}", flush=True)
        print(
            f"{setting:>6} extern at 1, 32, 64, 100, 127:",
            [sweeps["global"]["extern"][v - 1] for v in (1, 32, 64, 100, 127)],
        )
    return 1 if failed else 0


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("image", type=Path)
    ap.add_argument("sram", type=Path)
    ap.add_argument("--cache", type=Path, help="settled emulator state, written if absent")
    ap.add_argument("--ticks", type=int, default=8, help="harness ticks after each message")
    return run(ap.parse_args(argv))


if __name__ == "__main__":
    sys.exit(main())

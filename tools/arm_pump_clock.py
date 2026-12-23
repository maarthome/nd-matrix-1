#!/usr/bin/env python3
"""The PUMP Master Clock word: ARM tempo word and PNO core 1 accumulator (OQ36, D316).

Evidence for `docs/research/pump-clock-writer.md`. Two runs, both firmware only (no hardware):

* `capture`  boot the ARM harness with a `.ns4p` in the EEPROM and print every DSP store to the PNO
             clock words `DM(0xB0150..0xB0180)`: tempo word `R1` at `DM(0xB016E)` (pc `0xC023D7B4`);
* `edit`     boot with a program, then run the firmware's tempo listener with new tempos (a
             runtime Master Clock edit) and print the clock words the ARM stores;
* `live`     drive the PNO core 1 image in `sharc-live`, send `M 0xB016E R1`, run passes and read
             `DM(0xB0164)`: the clock word steps `R1 >> 8` per pass (floor, no carry).

    uv run --with unicorn --with capstone python tools/arm_pump_clock.py capture a25.ns4p
    python tools/arm_pump_clock.py edit a25.ns4p --bpm 90 150 126
    python tools/arm_pump_clock.py live target/PNO/core1_sram.bin target/release/sharc-live

Only addresses and counts are printed (no firmware bytes).
"""

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

# VERIFIED (docs/research/dsp-frame-rate.md): the ARM holds F as the float literal 0x47298A58.
DSP_FRAME_RATE_HZ = 44_444_000 / 1024
# VERIFIED: 5 of 5 ARM words (docs/research/data/pump-clock-arm-words.csv).
CLOCK_WORD_DM = 0xB016E  # PNO core 1: tempo word R1, written by the ARM store at pc 0xC023D7B4
CLOCK_POSITION_DM = 0xB0164  # PNO core 1: the accumulated position the ARM reads (>> 8, 24 bit)


def clock_increment(bpm: float) -> int:
    """ARM word `R1` for `DM(0xB016E)`: `round(bpm * 2^40 / (960 F))`; 0 for a bad tempo."""
    if not bpm > 0.0 or bpm == float("inf"):
        return 0
    return min(round(bpm * 2**40 / (960.0 * DSP_FRAME_RATE_HZ)), 0xFFFFFFFF)


def step_per_pass(r1: int) -> int:
    """Position step of one PNO pass: the fractional MAC `R1 * 2^23` keeps the high word, floor."""
    return (r1 & 0xFFFFFFFF) >> 8


def wrap_beats(bpm: float) -> float:
    """Beats per wrap of the 32 bit position at `bpm` (passes at `F / 2`): 32 up to the floor."""
    seconds = 2**32 / step_per_pass(clock_increment(bpm)) / (DSP_FRAME_RATE_HZ / 2.0)
    return seconds * bpm / 60.0


# VERIFIED (listing and run): the clock object's change listener `(obj, _, _, &id, value)` with the
# value as the first stack word. It handles `0x97` (`kMasterClockKbdSync`) and `0xDA`, and is the
# function the program recall itself reaches (from the notify call `0xC00EFB78`).
TEMPO_LISTENER = 0xC023D488
# VERIFIED (`docs/research/arm-edit-params.csv`): `Edt_Com_kMasterClockRate`, 30..240 BPM.
TEMPO_EDIT_ID = 0xDA
CLOCK_WORDS = range(0xB0164, 0xB0172)


def tempo_stores(rows: list[tuple[str, int, int]]) -> list[tuple[int, int]]:
    """`(dm, value)` of the PNO clock words among `(chip, dm, value)` messages."""
    return [(dm, value) for chip, dm, value in rows if chip == "PNO" and dm in CLOCK_WORDS]


def edit(program: Path, tempos: list[int]) -> int:  # pragma: no cover - needs the local firmware
    sys.path.insert(0, str(Path(__file__).parent))
    import arm_bulk_tables as abt
    import arm_edit_capture as aec
    import arm_emu as ae
    import arm_keydown as kd
    import arm_program_load as apl
    import arm_screens as sc
    import unicorn.arm_const as uc_arm

    d = Path("target/fw_unpacked")
    session = sc.Session(d / "bank0_CODE.bin", d / "bank0_SRAM.bin")
    emu = session.emu
    objects: list[int] = []
    emu.uc.hook_add(
        emu._u.UC_HOOK_CODE,
        lambda uc, *_: objects.append(uc.reg_read(uc_arm.UC_ARM_REG_R0)),
        begin=TEMPO_LISTENER,
        end=TEMPO_LISTENER,
    )
    eeprom = Path("target/oled/eeprom.bin").read_bytes()
    session.load_eeproms(apl.build_image(eeprom, program.read_bytes(), "p"))
    kd.install_board_present(emu)
    abt.real_port_capture(emu)
    session.boot()
    session.run(600)
    if not objects:
        sys.exit("the recall never reached the tempo listener")
    this = objects[0]
    emu.clear_messages()
    bad = 0
    for bpm in tempos:
        saved = [emu.reg(n) for n in range(16)]
        sp = (saved[13] - 0x400) & ~7
        emu.write32(sp, bpm)
        emu.write32(aec.SCRATCH, TEMPO_EDIT_ID)
        for n, value in ((0, this), (1, 0), (2, 0), (3, aec.SCRATCH), (13, sp), (14, ae.SENTINEL)):
            emu.set_reg(n, value)
        emu.run(TEMPO_LISTENER, ae.SENTINEL, 5_000_000)
        for n in range(16):
            emu.set_reg(n, saved[n])
        session.run(50)
        stores = tempo_stores([(m.chip, m.dm_word, m.word2) for m in emu.messages])
        emu.clear_messages()
        want = [(CLOCK_WORD_DM, clock_increment(bpm))]
        bad += stores != want
        print(bpm, "BPM:", [(hex(a), hex(v)) for a, v in stores], "law", hex(want[0][1]))
    return int(bool(bad))


def parse_capture_line(line: str) -> tuple[int, int] | None:  # pragma: no cover - trivial
    """`boot PNO 1 0xb016e 0x32bc1c 0xc023d7b4` -> `(dm word, value)`."""
    parts = line.split()
    if len(parts) >= 5 and parts[1] == "PNO":
        return int(parts[3], 16), int(parts[4], 16)
    return None


def capture(program: Path, ticks: int) -> None:  # pragma: no cover - needs unicorn and the firmware
    sys.path.insert(0, str(Path(__file__).parent))
    import arm_bulk_tables as abt
    import arm_keydown as kd
    import arm_program_load as apl
    import arm_screens as sc
    import arm_steady as ast

    d = Path("target/fw_unpacked")
    session = sc.Session(d / "bank0_CODE.bin", d / "bank0_SRAM.bin")
    eeprom = Path("target/oled/eeprom.bin").read_bytes()
    session.load_eeproms(apl.build_image(eeprom, program.read_bytes(), "p"))
    kd.install_board_present(session.emu)
    abt.real_port_capture(session.emu)
    pc = session.boot()
    if pc != ast.MAIN_LOOP:
        sys.exit(f"boot stopped at {pc:#x}, not the main loop: capture is incomplete")

    def show(tag: str) -> None:
        for m in session.emu.messages:
            if m.chip == "PNO" and 0xB0150 <= m.dm_word <= 0xB0180:
                print(tag, m.chip, m.core, hex(m.dm_word), hex(m.word2), hex(m.pc))

    show("boot")
    session.emu.clear_messages()
    for n in range(ticks):
        _, err = ast.run_ticking(session.emu, ast.INSNS_PER_TICK, per_tick=ast.INSNS_PER_TICK)
        if err:
            sys.exit(f"tick {n} failed: {err}: capture is incomplete")
        show(f"t{n}")
        session.emu.clear_messages()


def live(image: Path, exe: Path, r1_values: list[int]) -> None:  # pragma: no cover - subprocess
    proc = subprocess.Popen(  # noqa: S603
        [str(exe), str(image), "--pno"],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        bufsize=1,
    )
    assert proc.stdin is not None and proc.stdout is not None

    def cmd(line: str) -> str:
        proc.stdin.write(line + "\n")
        proc.stdin.flush()
        if line.startswith("M "):  # `M` poke has no reply line
            return ""
        return proc.stdout.readline().strip()

    proc.stdout.readline()  # READY
    for r1 in r1_values:
        cmd(f"M {CLOCK_WORD_DM:#x} {r1:#x}")
        cmd("P 1")
        a = int(cmd(f"D {CLOCK_POSITION_DM:#x} 1").split()[2], 16)
        cmd("P 1000")
        b = int(cmd(f"D {CLOCK_POSITION_DM:#x} 1").split()[2], 16)
        step = ((b - a) & 0xFFFFFFFF) / 1000
        print(f"R1 {r1:#x} step/pass {step} model {step_per_pass(r1)}")
    proc.stdin.write("Q\n")
    proc.stdin.flush()


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - thin CLI
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    cap = sub.add_parser("capture")
    cap.add_argument("program", type=Path)
    cap.add_argument("--ticks", type=int, default=0)
    ed = sub.add_parser("edit")
    ed.add_argument("program", type=Path)
    ed.add_argument("--bpm", type=int, nargs="+", default=[90, 150, 126])
    lv = sub.add_parser("live")
    lv.add_argument("image", type=Path)
    lv.add_argument("exe", type=Path)
    lv.add_argument(
        "--r1",
        type=lambda s: int(s, 0),
        nargs="+",
        default=[0x7F, 0x80, 0x17F, 0x180, 0x200, 0x32BC1C, 0x3051A1, 0x50880D, 0xC1468],
    )
    args = ap.parse_args(argv)
    if args.cmd == "edit":
        return edit(args.program, args.bpm)
    if args.cmd == "capture":
        capture(args.program, args.ticks)
    else:
        live(args.image, args.exe, args.r1)
    return 0


if __name__ == "__main__":  # pragma: no cover
    raise SystemExit(main())

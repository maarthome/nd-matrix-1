#!/usr/bin/env python3
"""What the ARM sends each DSP chip when an FX unit's amp type changes (To Rotary against off).

The B3 Leslie follow-up of D135 asked whether an amp type 7 (`To Rotary`) recall installs anything
of the Leslie on the FX chip. This boots the firmware with a program that stores type 7, edits the
amp type of every FX unit holding 7 to 0 and back (`fx_clients.find_units`, `apply_value`), and
prints the DSP words per chip and the routine words that differ between the two types.

    uv run --with unicorn python tools/arm_amp_type_messages.py <program with To Rotary>.ns4p

Needs `target/fw_unpacked` and `target/oled/eeprom.bin` (`arm_store.py`). Prints addresses and
counts only (no firmware bytes).
"""

from __future__ import annotations

import argparse
import sys
from collections import Counter
from collections.abc import Iterable
from pathlib import Path

# VERIFIED (`docs/research/arm-edit-params.csv`): `Edt_Effects_kAmpTypeNew`; 7 is To Rotary.
AMP_TYPE_ID = 0x1A7
TO_ROTARY = 7
# VERIFIED (`docs/research/leslie-gate.md`, `b3-leslie-fx-chip.md`): the B3 Leslie stage and its
# cabinet routine B.
LESLIE_ROUTINES = (0x1256AD, 0x1237F8)


def is_routine(word: int) -> bool:
    """A SHARC code pointer of the FX images (`0x12xxxx`)."""
    return word >> 16 == 0x12


def routine_changes(
    type7: Iterable[tuple[str, int, int, int]], type0: Iterable[tuple[str, int, int, int]]
) -> list[tuple[str, int, int, int, int]]:
    """`(chip, core, dm, word at 7, word at 0)` where the routine word differs between the edits.

    Rows are `(chip, core, dm, word)`; the last word of an address wins.
    """
    at7 = {(c, k, d): w for c, k, d, w in type7}
    at0 = {(c, k, d): w for c, k, d, w in type0}
    out = []
    for key in sorted(set(at7) | set(at0)):
        a, b = at7.get(key, 0), at0.get(key, 0)
        if a != b and (is_routine(a) or is_routine(b)):
            out.append((*key, a, b))
    return out


def leslie_words(rows: Iterable[tuple[str, int, int, int]]) -> Counter:
    """Count per chip of the words naming a Leslie routine."""
    return Counter(chip for chip, _, _, word in rows if word in LESLIE_ROUTINES)


def run(program: Path) -> int:  # pragma: no cover - needs the local firmware
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import arm_bulk_tables as abt
    import arm_edit_capture as aec
    import arm_keydown as kd
    import arm_program_load as apl
    import arm_screens as sc
    import arm_steady as ast
    import fx_clients as fxc

    d = Path("target/fw_unpacked")
    session = sc.Session(d / "bank0_CODE.bin", d / "bank0_SRAM.bin")
    emu = session.emu
    eeprom = Path("target/oled/eeprom.bin").read_bytes()
    session.load_eeproms(apl.build_image(eeprom, program.read_bytes(), "p"))
    kd.install_board_present(emu)
    abt.real_port_capture(emu)
    session.boot()
    session.run(600)

    def drain(extra: list) -> list[tuple[str, int, int, int]]:
        rows = [(m.chip, m.core, m.dm_word, m.word2) for m in extra + emu.messages]
        emu.clear_messages()
        return rows

    recall = drain([])
    print("leslie routine words in the recall, per chip:", dict(leslie_words(recall)))
    units = []
    for unit in fxc.find_units(emu):
        cell = aec.value_cell(emu, unit.address, AMP_TYPE_ID)
        if cell is not None and emu.read32(cell) == TO_ROTARY:
            units.append(unit)
    if not units:
        sys.exit("no FX unit holds amp type 7")
    for unit in units:
        sent: dict[int, list] = {}
        for value in (0, TO_ROTARY):
            during, _, error = aec.apply_value(emu, unit.address, AMP_TYPE_ID, value, window=1)
            if error:
                sys.exit(f"unit {unit.index}: {error}")
            # `after` is still in `emu.messages`, so only `during` is added by hand
            _, error = ast.run_ticking(emu, 100 * ast.INSNS_PER_TICK, per_tick=ast.INSNS_PER_TICK)
            if error:
                sys.exit(f"unit {unit.index}: {error}")
            sent[value] = drain(during)
        for value, rows in sent.items():
            chips = Counter(f"{chip}{core}" for chip, core, _, _ in rows)
            print(f"unit {unit.index} type {value}: {dict(sorted(chips.items()))}")
            print(f"  leslie routine words: {dict(leslie_words(rows))}")
        for chip, core, dm, a, b in routine_changes(sent[TO_ROTARY], sent[0]):
            print(f"  {chip}{core} {dm:#x}: type 7 {a:#x}, type 0 {b:#x}")
    return 0


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - thin CLI
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("program", type=Path)
    return run(ap.parse_args(argv).program)


if __name__ == "__main__":  # pragma: no cover
    raise SystemExit(main())

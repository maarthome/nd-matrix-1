#!/usr/bin/env python3
"""Recall a patched `.ns4p` in the ARM firmware and read back program fields we decode.

Each field below is written at the payload bit the decoder reads (`cbin/audio_routing.rs`) with a
value of its own, the program is stored as the EEPROM Store record (`arm_program_load.py`) and
recalled by a full boot, and the value cells of its edit id are read. A field passes when the
firmware holds the values written here.

    C=target/fw_unpacked
    python tools/arm_program_fields.py $C/bank0_CODE.bin $C/bank0_SRAM.bin \
        --eeprom target/oled/eeprom.bin program.ns4p

`--eeprom` is the image of `arm_store.py store`. A recall takes about a minute. Needs `unicorn`
and the unpacked firmware; reads nothing but the local files (derived data, never committed).
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path
from typing import NamedTuple

# The `.ns4p` payload starts after the 48-byte CBIN header.
HEADER = 48
# VERIFIED (run): the value getter `(store, &{id, 0})` of the edit handlers
# (`arm_program_globals.py`); hooking it gives the stores that hold an id.
VALUE_GETTER = 0xC00D04D0


class Field(NamedTuple):
    name: str
    edit_id: int
    bit: int
    width: int
    value: int  # what the probe writes


# VERIFIED (`docs/research/arm-edit-params.csv`): ids; bits of `cbin/audio_routing.rs`.
FIELDS = (
    Field("bus_organ", 0x58, 294, 2, 1),
    Field("bus_leslie", 0x59, 296, 3, 2),
    Field("bus_piano_a", 0x5A, 299, 2, 3),
    Field("bus_piano_b", 0x5B, 301, 3, 1),
    Field("bus_synth_a", 0x5C, 304, 2, 2),
    Field("bus_synth_b", 0x5D, 306, 3, 3),
    Field("bus_synth_c", 0x5E, 309, 3, 1),
)


def put_bits(data: bytearray, position: int, width: int, value: int) -> None:
    """Writes `value` MSB first at payload bit `position`."""
    for k in range(width):
        byte, bit = HEADER + (position + k) // 8, 7 - (position + k) % 8
        data[byte] = data[byte] & ~(1 << bit) | (((value >> (width - 1 - k)) & 1) << bit)


def patch(program: bytes, fields: tuple[Field, ...] = FIELDS) -> bytes:
    """`program` with every field set to its probe value."""
    out = bytearray(program)
    for f in fields:
        put_bits(out, f.bit, f.width, f.value)
    return bytes(out)


def mismatches(got: dict[str, list[int]], fields: tuple[Field, ...] = FIELDS) -> list[str]:
    """Lines for the fields whose recalled values are not the one written."""
    return [
        f"{f.name}: wrote {f.value}, recalled {got.get(f.name, [])}"
        for f in fields
        if got.get(f.name) != [f.value]
    ]


def recall(ns: argparse.Namespace) -> dict[str, list[int]]:  # pragma: no cover - local firmware
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import arm_edit_capture as cap
    import arm_program_load as pl
    import arm_screens as sc
    import fx_clients as fxc
    import unicorn.arm_const as uc_arm

    program = patch(ns.program.read_bytes())
    session = sc.Session(ns.image, ns.sram)
    emu = session.emu
    stores: set[int] = set()

    def on_get(uc, *_):
        stores.add(uc.reg_read(uc_arm.UC_ARM_REG_R0))

    emu.uc.hook_add(emu._u.UC_HOOK_CODE, on_get, begin=VALUE_GETTER, end=VALUE_GETTER)
    session.load_eeproms(pl.build_image(ns.eeprom.read_bytes(), program, "Probe"))
    session.boot()
    session.run(ns.ticks)
    stores.update(fxc.scan_word(emu, fxc.UNIT_VTABLE))
    stores.update(s.address for s in cap.find_stores(emu))
    got: dict[str, list[int]] = {}
    for f in FIELDS:
        values: set[int] = set()
        for store in sorted(stores):
            cell = cap.value_cell(emu, store, f.edit_id)
            if cell:
                try:
                    values.add(emu.read32(cell))
                except Exception:  # unmapped: not a store of this id
                    continue
        got[f.name] = sorted(values)
    return got


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - needs the local firmware
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("image", type=Path)
    ap.add_argument("sram", type=Path)
    ap.add_argument("--eeprom", type=Path, required=True)
    ap.add_argument("program", type=Path)
    ap.add_argument("--ticks", type=int, default=300)
    ns = ap.parse_args(argv)
    got = recall(ns)
    for f in FIELDS:
        print(f"{f.name}: wrote {f.value}, recalled {got[f.name]}")
    bad = mismatches(got)
    print(f"{len(FIELDS) - len(bad)} of {len(FIELDS)} fields equal")
    return int(bool(bad))


if __name__ == "__main__":
    sys.exit(main())

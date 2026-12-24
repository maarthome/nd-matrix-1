#!/usr/bin/env python3
"""Checks the Leslie cabinet FIR tables of `bank0_CODE` against the DSP words of the boot log.

The ARM holds each cabinet as `n` words, newest tap first, each a signed 24-bit fraction
(`word * 2^-23`), and sends them to PNO core 1 with the oldest tap at the lowest DM address
(`docs/research/leslie-cab-tables.md`). Prints counts only, never table words (D20, D128).

    python tools/arm_leslie_cab.py target/fw_unpacked/bank0_CODE.bin target/bulk/pno_core1.script
"""

from __future__ import annotations

import argparse
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from fx_leslie_ir import boot_state  # noqa: E402

LOAD_BASE = 0xC0000000
LAGS = 402
#: name: (table address in OS v1.66, taps sent, DM address of lag 401)
CABINETS = {
    "left": (0xC053BFA4, 363, 0x967FE),
    "right": (0xC053CC3C, 398, 0x96634),
}


def q23_bits(word: int) -> int:
    """The `f32` bits of the signed 24-bit fraction in the low three bytes of `word`."""
    value = word & 0xFFFFFF
    if value & 0x800000:
        value -= 1 << 24
    return struct.unpack("<I", struct.pack("<f", value * 2.0**-23))[0]


def lag_bits(code: bytes, address: int, length: int) -> list[int]:
    """`f32` bits of lags 0..402 of one cabinet: the table, then zeros."""
    words = struct.unpack_from(f"<{length}I", code, address - LOAD_BASE)
    return [q23_bits(w) for w in words] + [0] * (LAGS - length)


def mismatches(code: bytes, boot: dict[int, int], address: int, length: int, dm: int) -> int:
    """Lags where the table differs from the boot word (a word never written reads 0)."""
    want = lag_bits(code, address, length)
    return sum(1 for lag, bits in enumerate(want) if boot.get(dm + LAGS - 1 - lag, 0) != bits)


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - thin CLI
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("code", type=Path, help="bank0_CODE.bin (OS v1.66)")
    ap.add_argument("script", type=Path, help="pno_core1.script")
    ns = ap.parse_args(argv)
    code, boot = ns.code.read_bytes(), boot_state(ns.script)
    total = 0
    for name, (address, length, dm) in CABINETS.items():
        bad = mismatches(code, boot, address, length, dm)
        total += bad
        print(f"{name}: {length} taps at {address:#x}, {bad} of {LAGS} lags differ")
    return 1 if total else 0


if __name__ == "__main__":  # pragma: no cover
    raise SystemExit(main())

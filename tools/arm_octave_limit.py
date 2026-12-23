#!/usr/bin/env python3
"""Octave Shift limit of a layer by its key zone (firmware port of `0xC01B0F6C`).

The zone-range method `0xC010AA00` of a layer store reads `Edt_*_kOctaveShift` and passes it to
`0xC01B0F6C(split, code, octave, kind, [sp] = section class)`, whose result the layer plays. The
routine asks the lower and upper key of the zone (the bound functions of `arm_zone_map.py`) and
clamps the shift to `-((lower - 9) / 12) ..= (120 - upper) / 12`. The organ stores pass class 0,
the piano stores class 1 (same limits) and the synth stores class 2, one step wider on each side
(all three seen live, `--check` covers all three). This tool
holds that law as a model, checks it against the ARM function over every split state (`--check`)
and prints the digest that the Rust port (`engine/zone_octave.rs`) pins.

    C=target/fw_unpacked
    uv run --with unicorn python tools/arm_octave_limit.py --check $C/bank0_CODE.bin \
        $C/bank0_SRAM.bin --cache target/keydown.snap

Evidence: `docs/research/organ-octave-limit.md`.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

import arm_zone_map as zm

# VERIFIED (`0xC01B0F6C`, `--check`): the two offsets of the law, in keys.
BELOW_KEY, ABOVE_KEY = 9, 120
# VERIFIED (OS v1.66 `bank0_CODE.bin`): the limit routine; `--check` calls it, 0 mismatches.
FUNCTION = 0xC01B0F6C
# VERIFIED (OS v1.66): address of the pointer to the split state object (flags `+0xD0`, point
# positions `+0xD4`, `docs/research/zone-key-ranges.md`); `--check` writes the split states there.
SPLIT_STATE = 0xC059B334


def limits(lower: int, upper: int, widen: int = 0) -> tuple[int, int]:
    """Lowest and highest octave shift of a zone spanning the keys `lower ..= upper`."""
    return -((lower - BELOW_KEY) // 12) - widen, (ABOVE_KEY - upper) // 12 + widen


def clamp(octave: int, lower: int, upper: int, widen: int = 0) -> int:
    """The shift the layer plays for the stored `octave`."""
    lo, hi = limits(lower, upper, widen)
    return lo if lo > octave else min(hi, octave)


def zone_limits(code: int, flags, pos) -> tuple[int, int]:
    """Organ / piano limits of zone `code` under a split state."""
    lower, upper = zm.zone_range(code, True, flags, pos, (0, 0, 0))
    return limits(lower[0], upper[0])


def digest() -> int:
    """FNV-1a 64 over the limits of every mask, code and position triple."""
    h = 0xCBF29CE484222325
    for m in range(8):
        flags = (bool(m & 1), bool(m & 2), bool(m & 4))
        for code in range(12):
            for pos in ((a, b, c) for a in range(11) for b in range(11) for c in range(11)):
                for v in zone_limits(code, flags, pos):
                    h = ((h ^ (v & 0xFFFFFFFF)) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return h


def check(emu) -> int:  # pragma: no cover - needs the firmware
    """Compares the model with the ARM function; returns the number of mismatches."""
    import arm_steady as ast

    cfg = emu.read32(SPLIT_STATE)

    def call(code: int, octave: int, cls: int) -> int:
        # the fifth argument sits at the entry sp, which `call_preserving` derives like this
        emu.write32((emu.reg(13) - 0x800) & ~7, cls)
        r = ast.call_preserving(emu, FUNCTION, cfg, code, octave & 0xFFFFFFFF, 0)
        return r - (1 << 32) if r >> 31 else r

    bad = calls = 0
    for m in range(8):
        flags = (bool(m & 1), bool(m & 2), bool(m & 4))
        emu.write_bytes(cfg + 0xD0, bytes([1, *map(int, flags)]))
        for pos in ((a, b, c) for a in range(11) for b in range(11) for c in range(11)):
            for i in range(3):
                emu.write32(cfg + 0xD4 + 4 * i, pos[i])
            for code in range(12):
                lower, upper = zm.zone_range(code, True, flags, pos, (0, 0, 0))
                for cls, widen in ((0, 0), (1, 0), (2, 1)):
                    want = limits(lower[0], upper[0], widen)
                    got = (call(code, -100, cls), call(code, 100, cls))
                    calls += 2
                    bad += got != want
        # inside the limits the stored value passes through
        for code in range(12):
            for octave in range(-6, 7):
                lower, upper = zm.zone_range(code, True, flags, (10, 10, 10), (0, 0, 0))
                calls += 1
                bad += call(code, octave, 0) != clamp(octave, lower[0], upper[0])
    print(f"calls: {calls} mismatches: {bad}")
    return bad


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - thin CLI
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("--check", type=Path, nargs="+", help="CODE [SRAM] images to check against")
    ap.add_argument("--cache", type=Path)
    ns = ap.parse_args(argv)
    print(f"digest {digest():#018x}")
    if ns.check:
        sys.path.insert(0, str(Path(__file__).resolve().parent))
        import arm_keydown as kd

        rig = kd.build_rig(ns.check[0], ns.check[1] if len(ns.check) > 1 else None, ns.cache)
        return int(check(rig.emu) > 0)
    return 0


if __name__ == "__main__":
    sys.exit(main())

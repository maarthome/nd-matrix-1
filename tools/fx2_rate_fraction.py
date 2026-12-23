#!/usr/bin/env python3
"""How each `kFx2Type` rounds a fraction of the Mod 2 rate (`kFx2Rate`, `ns4-mrph`).

A morph dispatches the rate as Q16.16. For every type this dispatches a fraction and the whole
steps on both sides to one FX chain of the ARM and classifies the DSP words of the fraction:
`floor`, `ceil` (rounding to nearest when the fraction is one half or more) or `continuous`. A far
value goes first each time, so no result depends on what was sent before.

    uv run --with unicorn python tools/fx2_rate_fraction.py target/fw_unpacked/bank0_CODE.bin \
        target/fw_unpacked/bank0_SRAM.bin --snapshot target/settled.snap --unit 4

Units: 0 to 2 and 6 to 8 are synth chains, 3 and 9 organ, 4, 5, 10 and 11 piano. Findings:
`docs/research/morph-census.md` s7. Only derived numbers are printed.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

import arm_morph_fraction as mf

PARAMS_CSV = Path(__file__).resolve().parent.parent / "docs/research/arm-edit-params.csv"
TYPES = range(12)
# Fractions below, above and at one half, over the low, middle and high part of the range.
RATES = (40.25, 64.75, 100.5)
RATE_ID, TYPE_ID, ENABLE_ID = (f"Edt_Effects_kFx2{n}" for n in ("Rate", "Type", "Enable"))


def cell(value: float) -> int:
    """The Q16.16 cell word of the step value `value`."""
    return int(value * 65536) & 0xFFFFFFFF


def far_from(value: float) -> int:
    """A whole step far from `value`, sent first so that the next dispatch is a change."""
    return 0 if value >= 64 else 127


def rounding(words_of, x: float) -> str:  # noqa: ANN001 - `words_of(value) -> {address: word}`
    """Class of the words of the fraction `x` against the whole steps on both sides."""
    floor = int(x)
    whole = {step: words_of(step) for step in (floor, floor + 1)}
    return mf.classify(words_of(x), whole, floor)


def nearest(x: float) -> str:
    """The class that rounding to the nearest step (half up) gives at `x`."""
    return "ceil" if x - int(x) >= 0.5 else "floor"


def format_row(ty: int, classes: list[str], rates=RATES) -> str:  # noqa: ANN001
    verdict = "nearest" if classes == [nearest(x) for x in rates] else "OTHER"
    cells = " ".join(f"{x}:{c}" for x, c in zip(rates, classes, strict=True))
    return f"type {ty:2d}  {cells}  {verdict}"


def run(ns: argparse.Namespace) -> list[str]:  # pragma: no cover - needs the local firmware
    import arm_edit_capture as cap
    import fx_enable

    rig = fx_enable.Rig(ns.image, ns.sram, ns.snapshot, PARAMS_CSV)
    rate = rig.params[RATE_ID]
    out = []
    for ty in TYPES:
        address, _ = rig.reset(ns.unit, True)
        rig.set(address, TYPE_ID, ty)
        rig.set(address, ENABLE_ID, 1)

        def send(value: float, address: int = address) -> dict:
            during, later, error = cap.apply_value(
                rig.emu, address, rate.edit_id, cell(value), 2_000_000
            )
            if error:
                raise RuntimeError(f"{RATE_ID}={value}: {error}")
            return {
                (m.chip, m.core, m.path, m.dm_word): m.word2
                for m in during + later
                if (m.chip, m.core, m.path, m.dm_word) not in rig.noise
            }

        def words_of(value: float, send=send) -> dict:  # noqa: ANN001
            send(far_from(value))
            return send(value)

        out.append(format_row(ty, [rounding(words_of, x) for x in RATES]))
    return out


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - needs the local firmware
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("image", type=Path)
    ap.add_argument("sram", type=Path)
    ap.add_argument("--snapshot", type=Path, default=Path("target/settled.snap"))
    ap.add_argument("--unit", type=int, default=0)
    ns = ap.parse_args(argv)
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    print("\n".join(run(ns)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

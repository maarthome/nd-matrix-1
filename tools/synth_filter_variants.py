#!/usr/bin/env python3
"""The synth filter switches of packages W18 against a census, on top of the D1595 switches.

`lle_census_variants.py` renders one switch at a time; the open filter questions (beans `ns4-dowg`,
`ns4-o000`, `ns4-fcg1`, `ns4-q7fe`) are about the cutoff factor, the envelope law and the LFO
generator together. Same arguments and CSV as that tool, one row per variant and program:

    uv run python tools/synth_filter_variants.py --work W --backup BK.ns4b --out X.csv

`W` is a finished `lle_full_census.py` work directory and holds vendor-derived audio: keep it out of
the repository (D20).
"""

from __future__ import annotations

import sys

import lle_census_variants as cv

# The four switches of decision D1595 (pull request 1595), opt-in until it merges.
D1595 = ["--synth-lfo-unipolar", "--synth-stage3", "--synth-filter-drive", "--synth-fw-fm"]
LAW = ["--synth-filter-law", "1.0", "--synth-knob-words"]
ENV = ["--synth-fw-env-law"]
LFO = ["--synth-fw-lfo-gen"]
VARIANTS: dict[str, list[str]] = {
    "synth-w18-d1595": D1595,
    "synth-w18-lfo-gen": D1595 + LFO,
    "synth-w18-env": D1595 + ENV,
    "synth-w18-law": D1595 + LAW,
    "synth-w18-law-env": D1595 + LAW + ENV,
    "synth-w18-law-env-lfo-gen": D1595 + LAW + ENV + LFO,
}


def main(argv: list[str] | None = None) -> int:
    cv.SWITCHES |= VARIANTS
    args = list(sys.argv[1:] if argv is None else argv)
    for name in VARIANTS:
        args += ["--only", name]
    return cv.main(args)


if __name__ == "__main__":  # pragma: no cover
    sys.exit(main())

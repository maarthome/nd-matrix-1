#!/usr/bin/env python3
"""The Leslie words the ARM writes when it recalls a program, from `arm_dsp_capture.py` output.

Reads the gzip captures of a directory and prints, per program, the last word written to each
Leslie row address of PNO core 1: the three rotor speed words, the two send gains, the dry gain
and the four drive words (`-` when the capture holds no write).

    python tools/arm_leslie_recall.py target/rotary24_dsp

Evidence and the program selection: `docs/research/leslie-program-recall.md`.
"""

from __future__ import annotations

import argparse
import gzip
import sys
from collections.abc import Iterable
from pathlib import Path

#: VERIFIED (captured): the DSP addresses of `docs/research/b3-leslie-send-gains.md` and
#: `organ-preamp-search.md` s10.1.
WORDS = {
    "rotor": 0xB2F25,
    "horn": 0xB2F26,
    "follower": 0xB2FA1,
    "send": 0xB2FFA,
    "dry": 0xB2FF6,
    "drive_2d": 0xB2F2D,
    "drive_2e": 0xB2F2E,
    "drive_31": 0xB2F31,
    "drive_32": 0xB2F32,
}


def last_words(lines: Iterable[str]) -> dict[str, int]:
    """The last value of every word of [`WORDS`] that PNO core 1 (chip 2, core 1) received."""
    names = {address: name for name, address in WORDS.items()}
    out: dict[str, int] = {}
    for line in lines:
        p = line.split()
        if len(p) < 7 or (p[2], p[3], p[4]) != ("PNO", "2", "1"):
            continue
        name = names.get(int(p[5], 16))
        if name:
            out[name] = int(p[6], 16)
    return out


def table(captures: Iterable[Path]) -> list[str]:
    """One header line and one line per capture."""
    rows = ["program " + " ".join(WORDS)]
    for path in sorted(captures):
        with gzip.open(path, "rt") as f:
            words = last_words(f)
        cells = [f"{words[n]:#x}" if n in words else "-" for n in WORDS]
        rows.append(path.name.removesuffix(".txt.gz") + " " + " ".join(cells))
    return rows


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("captures", type=Path, help="output directory of arm_dsp_capture.py")
    ns = ap.parse_args(argv)
    files = list(ns.captures.glob("*.txt.gz"))
    if not files:
        print(f"no captures in {ns.captures}", file=sys.stderr)
        return 1
    print("\n".join(table(files)))
    return 0


if __name__ == "__main__":
    sys.exit(main())

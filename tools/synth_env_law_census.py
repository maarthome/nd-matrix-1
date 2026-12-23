#!/usr/bin/env python3
r"""Score native switch combinations against the same LLE census renders.

Reads the oracle renders of a finished (or partial) `lle_full_census.py` run and one native
output directory of `lle_census_native` per variant, and writes the per program gaps (derived
numbers only). Method: `docs/research/synth-env-law-census.md`.

    uv run python tools/synth_env_law_census.py --work W --base D=W --variant E=W/var/E \
        [--variant EF=W/var/EF] --programs list.txt --out X.csv

`list.txt` holds one program slug per line. A program counts for a variant when both sides sound
and a gap moved by at least `MOVED_DB` against the base.
"""

from __future__ import annotations

import argparse
import csv
import statistics
import sys
from pathlib import Path

import lle_census_audio as au
import lle_census_metrics as cm
import lle_full_census as fc

#: EMPIRICAL: median dry level gap of the firmware routing
#: (`docs/research/native-vs-lle-full-sound.md` s2), the unknown scale of the oracle buffer.
LEVEL_OFFSET_DB = 10.55
#: ASSUMED: a metric that moves by less than this is unchanged (as the census switch sweep).
MOVED_DB = 0.3
#: ASSUMED: a program is better or worse when its summed excess moves by more than this.
VERDICT = 0.1
METRICS = tuple(cm.LIMITS)
FIELDS = ["variant", "slug", *METRICS, "excess"]


def excess(gaps: dict[str, float]) -> float:
    """Summed excess over the census limits: the distance of one program from matching."""
    return sum(max(abs(gaps[m]) / cm.LIMITS[m] - 1.0, 0.0) for m in METRICS)


def moved(base: dict[str, float], new: dict[str, float]) -> bool:
    return any(abs(base[m] - new[m]) >= MOVED_DB for m in METRICS)


def summarise(gaps: dict[str, dict[str, dict]], base: str) -> list[dict]:
    """One row per variant over the programs present in every variant."""
    common = sorted(set.intersection(*(set(v) for v in gaps.values()))) if gaps else []
    rows = []
    for name, by_slug in gaps.items():
        delta = [
            excess(gaps[base][s]) - excess(by_slug[s])
            for s in common
            if moved(gaps[base][s], by_slug[s])
        ]
        rows.append(
            {
                "variant": name,
                "programs": len(common),
                "moved": len(delta),
                "better": sum(d > VERDICT for d in delta),
                "worse": sum(d < -VERDICT for d in delta),
                "excess": sum(excess(by_slug[s]) for s in common),
                "colour": median_colour(by_slug, common),
            }
        )
    return rows


def median_colour(by_slug: dict[str, dict], slugs: list[str]) -> float:
    """Median colour gap (level independent), 0 without programs."""
    return statistics.median(by_slug[s]["colour"] for s in slugs) if slugs else 0.0


def program_gaps(native: Path, oracle: dict, offset: float) -> dict[str, float] | None:
    """Native minus oracle per metric, `None` when a side is silent."""
    measure = au.measure(au.read_wav(native))
    if au.silent(measure) or au.silent(oracle):
        return None
    gaps = au.compare(measure, oracle)
    gaps["level"] -= offset
    return {m: float(gaps[m]) for m in METRICS}


def collect(
    work: Path, variants: dict[str, Path], slugs: list[str], offset: float
) -> dict[str, dict[str, dict]]:
    index = {r["slug"]: r for r in fc.load_index(work) if "error" not in r}
    out: dict[str, dict[str, dict]] = {name: {} for name in variants}
    for slug in slugs:
        row = index.get(slug)
        if row is None or not fc.done(work, slug, "wet"):
            continue
        oracle = au.measure(au.read_wav(fc.paths(work, slug, "wet")[0]))
        level = 8.5 if fc.piano_only(row) else offset
        for name, directory in variants.items():
            wav = directory / "native" / f"{slug}.{fc.native_variant(row, 'wet')}.wav"
            if wav.exists() and (gaps := program_gaps(wav, oracle, level)) is not None:
                out[name][slug] = gaps
    return out


def named(spec: str) -> tuple[str, Path]:
    name, sep, path = spec.partition("=")
    if not sep or not name or not path:
        raise argparse.ArgumentTypeError(f"expected NAME=DIR, got {spec!r}")
    return name, Path(path)


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("--work", type=Path, required=True)
    ap.add_argument("--base", type=named, required=True, help="NAME=DIR of the reference")
    ap.add_argument("--variant", type=named, action="append", default=[])
    ap.add_argument("--programs", type=Path, required=True)
    ap.add_argument("--level-offset", type=float, default=LEVEL_OFFSET_DB)
    ap.add_argument("--out", type=Path, required=True)
    ns = ap.parse_args(argv)
    variants = dict([ns.base, *ns.variant])
    gaps = collect(ns.work, variants, ns.programs.read_text().split(), ns.level_offset)
    with ns.out.open("w", newline="") as f:
        w = csv.DictWriter(f, FIELDS, lineterminator="\n")
        w.writeheader()
        for name, by_slug in gaps.items():
            for slug, g in sorted(by_slug.items()):
                cells = {m: f"{g[m]:.1f}" for m in METRICS}
                w.writerow({"variant": name, "slug": slug, **cells, "excess": f"{excess(g):.2f}"})
    for row in summarise(gaps, ns.base[0]):
        print(
            "{variant:6s} programs {programs} moved {moved} better {better} worse {worse} "
            "excess {excess:.1f} median colour {colour:.2f}".format(**row)
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())

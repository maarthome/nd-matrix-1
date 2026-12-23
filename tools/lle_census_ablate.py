#!/usr/bin/env python3
"""Which synth sub-system carries the effects-off gap of the full-sound census?

Renders the synth programs of a finished census (`lle_full_census.py`) again with one sub-system
off (`lle_census_native --ablate filter|unison|mod`) on BOTH sides, effects off, and compares the
gap with the one of the whole program. A gap that leaves with a sub-system belongs to it.

    uv run python tools/lle_census_ablate.py --work W --lle-dir DIR --backup BK.ns4b --out X.csv

Only programs the ablation changes are run. `W/abl/` holds vendor-derived files and audio.
"""

from __future__ import annotations

import argparse
import csv
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import lle_census_audio as au
import lle_census_metrics as cm
import lle_full_census as fc

KINDS = ("filter", "unison", "mod")
METRICS = ("level", "colour", "tail", "width")
FIELDS = ["ablation", "slug", "oracle_moved", "native_moved"] + [
    f"{s}_{m}" for s in ("base", "abl") for m in METRICS
]


def synth_programs(rows: list[dict], engines: tuple[tuple[str, ...], ...]) -> list[dict]:
    return [r for r in rows if "error" not in r and tuple(r["engines"]) in engines]


def changed(work: Path, out: Path, rows: list[dict]) -> list[dict]:
    """Ablated index rows whose program file differs from the census one."""
    keep = []
    for row in rows:
        original = work / "progs" / Path(row["program"]).name
        if Path(row["program"]).read_bytes() != original.read_bytes():
            keep.append(row)
    return keep


def dry_gaps(work: Path, row: dict, median: float) -> dict | None:
    """Effects-off gaps of one program of a census directory, `None` when a side is silent."""
    source = "wet" if fc.has_no_effects(row) else "dry"
    if not fc.done(work, row["slug"], source):
        return None
    oracle = au.measure(au.read_wav(fc.paths(work, row["slug"], source)[0]))
    name = f"{row['slug']}.{fc.native_variant(row, 'dry')}.wav"
    native = au.measure(au.read_wav(work / "native" / name))
    if au.silent(oracle) or au.silent(native):
        return None
    g = au.compare(native, oracle)
    g["level"] -= median
    return {k: g[k] for k in METRICS}


def moved(before: Path, after: Path) -> float:
    """How far the ablation moves one side: the colour gap between its two renders (dB)."""
    return au.compare(au.measure(au.read_wav(after)), au.measure(au.read_wav(before)))["colour"]


def sides_moved(work: Path, out: Path, whole: dict, row: dict) -> dict[str, str]:
    """`oracle_moved` and `native_moved` of one program, effects off."""
    oracle = [
        fc.paths(d, r["slug"], "wet" if fc.has_no_effects(r) else "dry")[0]
        for d, r in ((work, whole), (out, row))
    ]
    native = [
        d / "native" / f"{r['slug']}.{fc.native_variant(r, 'dry')}.wav"
        for d, r in ((work, whole), (out, row))
    ]
    return {"oracle_moved": f"{moved(*oracle):.1f}", "native_moved": f"{moved(*native):.1f}"}


def excess(gap: dict) -> float:
    return sum(max(abs(gap[m]) / cm.LIMITS[m] - 1.0, 0.0) for m in METRICS)


def run_kind(ns: argparse.Namespace, kind: str, base: list[dict], median: float) -> list[dict]:
    out = ns.work / "abl" / kind
    out.mkdir(parents=True, exist_ok=True)
    if not (out / "sounds").exists():
        (out / "sounds").symlink_to((ns.work / "sounds").resolve())
    only = out / "only.txt"
    only.write_text("".join(f"{r['entry']}\n" for r in base))
    if not (out / "index.jsonl").exists():
        cmd = fc.native_command(ns.bin / "lle_census_native", ns.backup, out, ns.jobs, only)
        subprocess.run(cmd + ["--ablate", kind], check=True, capture_output=True)
    rows = changed(ns.work, out, fc.load_index(out))
    pending = [r for r in rows if not fc.has_no_effects(r) and not fc.done(out, r["slug"], "dry")]
    pending += [r for r in rows if fc.has_no_effects(r) and not fc.done(out, r["slug"], "wet")]
    exe = (ns.bin / "lle_engine_run").resolve()

    def one(row: dict) -> None:
        variant = "wet" if fc.has_no_effects(row) else "dry"
        fc.run_oracle(out, ns.lle_dir, exe, row, variant)

    with ThreadPoolExecutor(ns.jobs) as pool:
        list(pool.map(one, pending))
    whole = {r["slug"]: r for r in base}
    result = []
    for row in rows:
        before = dry_gaps(ns.work, whole[row["slug"]], median)
        after = dry_gaps(out, row, median)
        if before is None or after is None:
            continue
        r = {"ablation": kind, "slug": row["slug"]}
        r |= sides_moved(ns.work, out, whole[row["slug"]], row)
        r |= {f"base_{m}": f"{before[m]:.1f}" for m in METRICS}
        r |= {f"abl_{m}": f"{after[m]:.1f}" for m in METRICS}
        result.append(r)
    return result


def summarise(rows: list[dict]) -> list[str]:
    """Markdown table: per ablation the median gaps before and after, and the excess it removes."""
    lines = [
        "| off on both sides | programs | colour dB | colour off dB | width dB | width off dB "
        "| level dB | level off dB | excess removed |",
        "|---|---:|---:|---:|---:|---:|---:|---:|---:|",
    ]
    for kind in KINDS:
        m = [r for r in rows if r["ablation"] == kind]
        if not m:
            continue
        med = lambda side, k: sorted(abs(float(r[f"{side}_{k}"])) for r in m)[len(m) // 2]  # noqa: B023,E731
        side = lambda r, s: {k: float(r[f"{s}_{k}"]) for k in METRICS}  # noqa: E731
        before = sum(excess(side(r, "base")) for r in m)
        removed = before - sum(excess(side(r, "abl")) for r in m)
        cells = [med("base", "colour"), med("abl", "colour"), med("base", "width")]
        cells += [med("abl", "width"), med("base", "level"), med("abl", "level")]
        share = 100.0 * removed / before if before else 0.0
        lines.append(
            f"| {kind} | {len(m)} | "
            + " | ".join(f"{c:.1f}" for c in cells)
            + f" | {removed:.1f} ({share:.0f}%) |"
        )
    return lines


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("--work", type=Path, required=True)
    ap.add_argument("--lle-dir", type=Path, required=True)
    ap.add_argument("--backup", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--bin", type=Path, default=Path("target/release"))
    ap.add_argument("--jobs", type=int, default=4)
    ns = ap.parse_args(argv)
    ns.work = ns.work.resolve()
    index = fc.load_index(ns.work)
    measured = [cm.measure_row(ns.work, r) for r in index if "error" not in r]
    median = cm.medians(measured).get("fw", 0.0)
    base = synth_programs(index, (("synth",),))
    rows: list[dict] = []
    for kind in KINDS:
        rows += run_kind(ns, kind, base, median)
        with ns.out.open("w", newline="") as f:
            w = csv.DictWriter(f, FIELDS, lineterminator="\n")
            w.writeheader()
            w.writerows(rows)
        print("\n".join(summarise(rows)), flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""Which opt-in switch of the native engine closes most of the full-sound census gap?

Renders the native wet side of a finished census (`lle_full_census.py`) once per switch and
measures it against the same oracle renders, so it costs no oracle time. Only the metric gaps
are kept; the audio is deleted after each switch.

    uv run python tools/lle_census_variants.py --work W --backup BK.ns4b --out X.csv [--only NAME]

One CSV row per (switch, program) the switch changes. Gaps are native minus oracle; `level` is
relative to the median dry gap of the oracle configuration, as in the census.
"""

from __future__ import annotations

import argparse
import csv
import hashlib
import os
import shutil
import subprocess
import sys
from pathlib import Path

import lle_census_audio as au
import lle_census_metrics as cm
import lle_full_census as fc

#: Name to the engine flags of `lle_census_native`; `wave_tables` also needs `--wave-tables`.
SWITCHES: dict[str, list[str]] = {
    name: [f"--{name}"]
    for name in (
        "synth-stage3 synth-knob-words synth-fm-unison synth-fixed-osc-ctrl "
        "synth-osc-ctrl-env-velocity synth-octave-limit synth-arp-range-law "
        "synth-arp-accent-law synth-glide-law synth-stage-unison synth-unison-weights "
        "synth-fw-env-law synth-lfo-unipolar synth-filter-drive synth-fw-adr-law "
        "synth-settled-rates synth-wave-bank synth-fw-fm synth-filter-gain synth-fw-filter "
        "synth-noise-row-oracle synth-sustain-pedal synth-fw-cutoff synth-fw-osc-ctrl "
        "synth-arp-step-law synth-mono-return-law synth-vibrato-law synth-fw-shape "
        "synth-fw-lfo-gen synth-pure-waves sample-deemphasis program-fx-global program-performance "
        "firmware-piano-bus piano-slew-fw "
        "firmware-piano-dyn-comp piano-keyup-fw piano-unison-fw piano-stream-edges "
        "firmware-piano-timbre firmware-piano-string-res firmware-piano-chain piano-smp-ring "
        "piano-type-gating firmware-master-stage firmware-swell-law firmware-bend-law "
        "fx-defaults-firmware firmware-all"
    ).split()
}
SWITCHES |= {
    "sample-pitch-fw": ["--sample-pitch", "fw"],
    # the switches that each gained on their own, together
    "synth-combo": [
        f"--synth-{n}"
        for n in "stage3 filter-gain unison-weights filter-drive fw-env-law knob-words".split()
    ],
    "b3-processor": ["--b3-processor", "on"],
    "b3-scanner": ["--b3-scanner", "on"],
    "b3-percussion-gain": ["--b3-percussion-gain", "on"],
    "b3-percussion-envelope": ["--b3-percussion-envelope", "on"],
    "b3-tail": ["--b3-tail", "on"],
    "b3-bass-processor": ["--b3-bass-processor", "on"],
    "farfisa-processor": ["--farfisa-processor", "on"],
    "vox-key-queue": ["--vox-key-queue", "on"],
    "vox-vibrato-program": ["--vox-vibrato-program", "on"],
    "organ-key-click": ["--organ-key-click", "on"],
    "organ-level-firmware": ["--organ-level", "firmware"],
    "organ-tone-firmware": ["--tone-source", "firmware"],
    "leslie-firmware": ["--leslie", "firmware"],
    # the defaults, with the OS update file the app takes as input (D129)
    "wave-tables": [],
}
#: A gap that moves by less than this (dB) on every metric counts as unchanged.
MOVED_DB = 0.3
METRICS = ("level", "colour", "tail", "width")
FIELDS = ["switch", "slug"] + [f"{s}_{m}" for s in ("base", "new") for m in METRICS]


def gaps(native: Path, oracle: dict, median: float) -> dict | None:
    m = au.measure(au.read_wav(native))
    if au.silent(m):
        return None
    g = au.compare(m, oracle)
    g["level"] -= median
    return {k: g[k] for k in METRICS}


def baselines(work: Path, rows: list[dict]) -> dict[str, dict]:
    """Per program with a sounding oracle: its oracle measure, default gaps and WAV hash."""
    measured = [cm.measure_row(work, r) for r in rows]
    med = cm.medians(measured)
    out = {}
    for row, m in zip(rows, measured):
        if m["status"] != "ok":
            continue
        wav = work / "native" / f"{row['slug']}.{fc.native_variant(row, 'wet')}.wav"
        oracle = au.measure(au.read_wav(fc.paths(work, row["slug"], "wet")[0]))
        median = med.get(m["config"], 0.0)
        out[row["slug"]] = {
            "row": row,
            "oracle": oracle,
            "median": median,
            "name": wav.name,
            "hash": hashlib.sha256(wav.read_bytes()).digest(),
            "gaps": gaps(wav, oracle, median),
        }
    return out


def moved(base: dict, new: dict) -> bool:
    return any(abs(base[m] - new[m]) >= MOVED_DB for m in METRICS)


def needs_wave_tables(name: str) -> bool:
    """Switches whose firmware path reads tables of the OS update file (`NS4_WAVE_TABLES`)."""
    prefixes = ("wave-tables", "synth-wave-bank", "firmware-all", "farfisa-", "b3-", "vox-")
    return name.startswith((*prefixes, "organ-"))


def engines_of(name: str) -> set[str]:
    """Engines whose programs switch `name` can change; empty means every program."""
    if name.startswith("synth-"):
        return {"synth", "sample"}
    if name.startswith("sample-"):
        return {"sample"}
    if name.startswith(("piano-", "firmware-piano-")):
        return {"piano"}
    if name.startswith(("b3-", "vox-", "organ-", "farfisa-", "leslie-")):
        return {"organ"}
    return set()


def programs_of(name: str, base: dict[str, dict]) -> dict[str, dict]:
    want = engines_of(name)
    return {k: b for k, b in base.items() if not want or want & set(b["row"]["engines"])}


def run_switch(ns: argparse.Namespace, name: str, base: dict[str, dict]) -> list[dict]:
    """Rows of the programs whose gaps switch `name` moves."""
    out = ns.work / "var" / name
    shutil.rmtree(out, ignore_errors=True)
    out.mkdir(parents=True)
    # the extracted sounds are the same for every switch
    (out / "sounds").symlink_to((ns.work / "sounds").resolve())
    exe = ns.bin / "lle_census_native"
    base = programs_of(name, base)
    only = out / "only.txt"
    only.write_text("".join(f"{b['row']['entry']}\n" for b in base.values()))
    cmd = fc.native_command(exe, ns.backup, out, ns.jobs, only)
    env = dict(os.environ)
    if needs_wave_tables(name):
        env["NS4_WAVE_TABLES"] = str(ns.wave_tables.resolve())
    subprocess.run(cmd + ["--no-dry"] + SWITCHES[name], check=True, capture_output=True, env=env)
    rows = []
    for slug, b in base.items():
        wav = out / "native" / b["name"]
        if not wav.exists() or hashlib.sha256(wav.read_bytes()).digest() == b["hash"]:
            continue
        new = gaps(wav, b["oracle"], b["median"])
        if new is None or b["gaps"] is None:
            continue
        if moved(b["gaps"], new):
            row = {"switch": name, "slug": slug}
            row |= {f"base_{m}": f"{b['gaps'][m]:.1f}" for m in METRICS}
            row |= {f"new_{m}": f"{new[m]:.1f}" for m in METRICS}
            rows.append(row)
    shutil.rmtree(out)
    return rows


def excess(row: dict, side: str) -> float:
    """Summed excess over the census limits, the distance one program is from matching."""
    return sum(max(abs(float(row[f"{side}_{m}"])) / cm.LIMITS[m] - 1.0, 0.0) for m in METRICS)


def summarise(rows: list[dict]) -> list[tuple]:
    """Per switch: programs moved, better, worse, and the summed excess it removes."""
    out: dict[str, list] = {}
    for r in rows:
        s = out.setdefault(r["switch"], [0, 0, 0, 0.0])
        d = excess(r, "base") - excess(r, "new")
        s[0] += 1
        s[1] += d > 0.1
        s[2] += d < -0.1
        s[3] += d
    return sorted(((k, *v) for k, v in out.items()), key=lambda t: -t[4])


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("--work", type=Path, required=True)
    ap.add_argument("--backup", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--wave-tables", type=Path, required=True, help="OS update file")
    ap.add_argument("--bin", type=Path, default=Path("target/release"))
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--only", action="append", choices=sorted(SWITCHES))
    ns = ap.parse_args(argv)
    ns.work = ns.work.resolve()
    base = baselines(ns.work, [r for r in fc.load_index(ns.work) if "error" not in r])
    rows: list[dict] = []
    for name in ns.only or SWITCHES:
        try:
            got = run_switch(ns, name, base)
        except subprocess.CalledProcessError as e:
            print(f"{name}: failed: {e.stderr[-300:]!r}", file=sys.stderr, flush=True)
            continue
        rows += got
        print(name, summarise(got) or "no program moved", flush=True)
        with ns.out.open("w", newline="") as f:
            w = csv.DictWriter(f, FIELDS, lineterminator="\n")
            w.writeheader()
            w.writerows(rows)
    for line in summarise(rows):
        print("%-28s moved %3d better %3d worse %3d removed %7.1f" % line)
    return 0


if __name__ == "__main__":
    sys.exit(main())

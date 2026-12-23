"""Piano against organ level on one scale: the native core against the LLE (OQ24, OQ86).

Organ programs run in `lle_engine_run --fx-routing firmware` (organ lane to FX1 at unity, D1199),
as organ-only copies with the rotary off,
the swell pedal at 127 and the organ FX off. Piano programs run in
`lle_golden --scenario smp-key` (real SMP image); the SMP bus tap (`ring = bus * 2^-29`) times the
FX1 piano words and the master word and DAC doubling is the firmware's DAC fraction. The golden
harness's own host output is not used: its `assumed` SMP port feeds both FX1 pair buses.

Levels: mono mix, RMS over 0.0875 to 0.2375 s after the first sound (`organ_level_census`).

    python tools/lle_piano_organ_balance.py --bin target/release --images target/lle/img \
        --unpacked target/fw_unpacked --eeprom target/oled/eeprom.bin --backup BK.ns4b \
        --work target/lle/balance --json out.json

The images, programs, pianos and WAVs stay under git-ignored directories (D20, D128).
Provenance: EMPIRICAL (measurement script); the gain words are those of `level_chain.rs`.
"""

from __future__ import annotations

import argparse
import json
import math
import re
import shutil
import statistics
import subprocess
import sys
import zipfile
from pathlib import Path

from organ_level_census import held_rms_db

#: FX1 piano bus words and master word. VERIFIED: `crates/nord-core/src/level_chain.rs`.
PIANO_BUS_WORDS = (1.14, 2.5)
MASTER_WORD = 0.1866
#: Host word to DAC word, `fix(clip(2 x))`. VERIFIED (lle-amp-stage addendum 9).
DAC_DB = 20.0 * math.log10(2.0)

NOTE = 60
TICKS = 12000
NOTE_ON_TICK = 2000
VELOCITIES = (64, 100, 127)

#: Factory programs whose scene I has an organ layer and the rotary off (the rotary stage is not
#: run by this route, so a rotary program's lane is not its organ level). Rendered organ only.
ORGAN = (
    "Program/Bank A/B3 Old Forest.ns4p",
    "Program/Bank A/Space Drama II.ns4p",
    "Program/Bank A/Tiny Transistor.ns4p",
    "Program/Bank A/Vintage Vox J3.ns4p",
    "Program/Bank B/Cathedral Pipes.ns4p",
    "Program/Bank B/Wormhole Organ.ns4p",
    "Program/Bank D/Door Knob.ns4p",
    "Program/Bank D/Nox Split.ns4p",
    "Program/Bank D/Rehearsal Pipes.ns4p",
    "Program/Bank E/Vibra-Spin Whl.ns4p",
    "Program/Bank F/90s Organ.ns4p",
)
#: Factory programs with one piano layer alone and every FX off.
PIANO = (
    "Program/Bank A/Felt Upright.ns4p",
    "Program/Bank A/Velvet Grand.ns4p",
    "Program/Bank A/White Grand.ns4p",
)

ORGAN_NATIVE = {"default": [], "chain": ["--organ-level", "chain"]}
PIANO_NATIVE = {
    "default": [],
    "chain": ["--firmware-piano-chain"],
    "chain_fx1": ["--firmware-piano-fx1"],
}
#: (organ variant, piano variant) pairs whose balance is compared with the LLE's.
PAIRS = (("default", "default"), ("chain", "chain"), ("chain", "chain_fx1"))


def piano_tap_to_dac_db() -> float:
    """SMP bus tap level to DAC level: the two FX1 words, the master word and the DAC doubling."""
    return 20.0 * math.log10(PIANO_BUS_WORDS[0] * PIANO_BUS_WORDS[1] * MASTER_WORD * 2.0)


def balance_errors(organ: list[dict], piano: list[dict]) -> dict:
    """Error of the native organ-minus-piano level against the LLE's, over all program pairs.

    Each row holds `lle` and one level per native variant, in dB. The result per
    `organ+piano` variant pair has the mean, mean absolute and largest absolute error.
    """
    out = {}
    for o_var, p_var in PAIRS:
        errs = [
            (o[o_var] - p[p_var]) - (o["lle"] - p["lle"])
            for o in organ
            for p in piano
            if None not in (o[o_var], p[p_var], o["lle"], p["lle"])
        ]
        if errs:
            out[f"{o_var}+{p_var}"] = {
                "n": len(errs),
                "mean": statistics.fmean(errs),
                "mean_abs": statistics.fmean(abs(e) for e in errs),
                "max_abs": max(abs(e) for e in errs),
            }
    return out


def level_errors(rows: list[dict], variants: tuple[str, ...]) -> dict:
    """Native minus LLE level (dB) per variant: mean and standard deviation."""
    out = {}
    for var in variants:
        d = [r[var] - r["lle"] for r in rows if None not in (r[var], r["lle"])]
        if d:
            out[var] = {"n": len(d), "mean": statistics.fmean(d), "sd": statistics.pstdev(d)}
    return out


def piano_entry(render_log: str) -> str:
    """The `.npno` entry of piano layer A from the `Sounds:` line of `ns4 render-patch`."""
    found = re.search(r'piano_a: Some\("([^"]+)"\)', render_log)
    if not found:
        raise ValueError("no piano_a sound in the render log")
    return found.group(1)


def fresh_dir(path: Path) -> Path:
    """An empty directory at `path`: a rerun reads no WAV or link of an earlier one."""
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True)
    return path


def run(cmd: list) -> str:  # pragma: no cover - runs tools
    res = subprocess.run([str(c) for c in cmd], capture_output=True, text=True)
    if res.returncode:
        sys.exit(f"{cmd}\n{res.stdout[-2000:]}\n{res.stderr[-2000:]}")
    return res.stdout


def native(a, entry: str, out: Path, flags: list[str], velocity: int) -> tuple:  # pragma: no cover
    cmd = [a.bin / "ns4", "render-patch", entry, "--backup", a.backup, "--note", NOTE]
    log = run(
        [*cmd, "--velocity", velocity, "--frames", 24000, "--hold", 12000, *flags, "--wav", out]
    )
    return held_rms_db(out.read_bytes()), log


def native_organ(a, prog: Path, out: Path, flags: list[str]) -> float | None:  # pragma: no cover
    cmd = [a.bin / "ns4", "render-patch", prog, "--note", NOTE, "--velocity", 100]
    run([*cmd, "--frames", 24000, "--hold", 12000, *flags, "--wav", out])
    return held_rms_db(out.read_bytes())


def world(a, d: Path, program: Path, eeprom_name: str) -> None:  # pragma: no cover - needs images
    (d / "arm").mkdir(parents=True, exist_ok=True)
    for chip in ("FX", "PNO", "ORG", "SY", "SMP"):
        if not (d / chip).exists():  # the piano world is built twice in one directory
            (d / chip).symlink_to((a.images / chip).resolve())
    for f in ("bank0_CODE.bin", "bank0_SRAM.bin"):
        shutil.copy(a.unpacked / f, d / "arm" / f)
    here = Path(__file__).resolve().parent
    run(
        [
            sys.executable,
            here / "make_program_eeprom.py",
            a.eeprom,
            program,
            d / "arm" / eeprom_name,
        ]
    )


def organ_row(a, z: zipfile.ZipFile, entry: str) -> dict:  # pragma: no cover - needs firmware
    d = fresh_dir(a.work / Path(entry).stem.replace(" ", "_"))
    src, prog = d / "program.ns4p", d / "nofx.ns4p"
    src.write_bytes(z.read(entry))
    engine = json.loads(run([a.bin / "ns4", "inspect", src, "--json"]))["organ"]["model"]
    run([a.bin / "ns4", "store-program", src, prog, "--organ-only", "--organ-fx", "off"])
    world(a, d, prog, "eeprom.bin")
    wav = d / "lle.wav"
    cmd = [a.bin / "lle_engine_run", "--dir", d, "--ticks", TICKS, "--runs", 1]
    cmd += ["--note-on", f"{NOTE_ON_TICK}:{NOTE}:100", "--cc", "1000:4:127", "--keep-boot-ports"]
    run([*cmd, "--volume", 127, "--fx-reverb", "off", "--fx-routing", "firmware", "--wav", wav])
    lle = held_rms_db(wav.read_bytes())
    row = {"entry": entry, "engine": engine, "lle": None if lle is None else lle + DAC_DB}
    for name, flags in ORGAN_NATIVE.items():
        row[name] = native_organ(a, prog, d / f"{name}.wav", flags)
    return row


def piano_rows(a, z: zipfile.ZipFile, entry: str) -> list[dict]:  # pragma: no cover
    d = fresh_dir(a.work / Path(entry).stem.replace(" ", "_"))
    prog = d / "program.ns4p"
    prog.write_bytes(z.read(entry))
    world(a, d, prog, "eeprom-piano.bin")
    world(a, d, prog, "eeprom.bin")
    capture = [sys.executable, Path(__file__).resolve().parent / "arm_bulk_tables.py", "capture"]
    capture += [a.unpacked / "bank0_CODE.bin", a.unpacked / "bank0_SRAM.bin"]
    run([*capture, "--eeprom", d / "arm" / "eeprom.bin", "--out", d / "bulk"])
    shutil.copy(d / "bulk" / "boot_log.jsonl", d / "boot_log.jsonl")
    _, log = native(a, entry, d / "probe.wav", [], 100)
    (d / "arm" / "piano.npno").write_bytes(z.read(piano_entry(log)))
    rows = []
    for vel in VELOCITIES:
        wavs = d / f"wav{vel}"
        cmd = [a.bin / "lle_golden", "--dir", d, "--scenario", "smp-key", "--ticks", TICKS]
        run([*cmd, "--velocity", vel, "--pins", d / f"pins{vel}.txt", "--write", "--wav", wavs])
        lle = held_rms_db((wavs / f"smp-key_{TICKS}_smp.wav").read_bytes())
        row = {"entry": entry, "velocity": vel}
        row["lle"] = None if lle is None else lle + piano_tap_to_dac_db()
        for name, flags in PIANO_NATIVE.items():
            row[name], _ = native(a, entry, d / f"{name}{vel}.wav", flags, vel)
        rows.append(row)
    (d / "arm" / "piano.npno").unlink()
    return rows


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - needs firmware
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    for name in ("bin", "images", "unpacked", "eeprom", "backup", "work", "json"):
        ap.add_argument(f"--{name}", type=Path, required=True)
    a = ap.parse_args(argv)
    with zipfile.ZipFile(a.backup) as z:
        organ = [organ_row(a, z, e) for e in ORGAN]
        piano = [r for e in PIANO for r in piano_rows(a, z, e)]
    result = {
        "organ": organ,
        "piano": piano,
        "organ_level_errors": level_errors(organ, tuple(ORGAN_NATIVE)),
        "piano_level_errors": level_errors(piano, tuple(PIANO_NATIVE)),
        "balance_errors": balance_errors(organ, piano),
        "balance_errors_by_engine": {
            e: balance_errors([r for r in organ if r["engine"] == e], piano)
            for e in sorted({r["engine"] for r in organ})
        },
    }
    a.json.write_text(json.dumps(result, indent=1) + "\n")
    print(json.dumps({k: v for k, v in result.items() if k.endswith("errors")}, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

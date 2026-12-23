#!/usr/bin/env python3
r"""Piano layers A and B of every two-layer program: the LLE layer bus against the native voices.

For each program with both piano layers enabled, and for each layer, a copy with the other layer
switched off (checksum refreshed) goes through both sides:

* LLE: the emulated ARM recalls it, one note is held and the SMP layer bus is tapped
  (`arm_dsp_live.py --bus-tap`, bus `0x9404E` layer A, `0x9405A` layer B);
* native: `piano_layer_dry` renders the same layer of the same bytes before level and FX.

The held-window level of each side gives `gap = LLE - native` per layer. Both sides carry the same
fixed scale error, so `delta = gap(B) - gap(A)` is what layer B does differently. One JSON line per
program and layer (numbers only). Scratch copies of the sound are deleted after each run.

    cargo build --release -p nord-sharc --bin sharc-live
    cargo build --release -p nord-tools --bin piano_layer_dry
    uv run --with unicorn --with capstone python tools/piano_layer_bus.py \
        --programs factory_programs/Program --ns4b B.ns4b --fw-dir target/fw_unpacked \
        --eeprom target/oled/eeprom.bin --smp target/oracle/smp.bin --out target/layer-bus
"""

from __future__ import annotations

import argparse
import json
import statistics
import struct
import subprocess
import sys
import zlib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import arm_piano_bind as pb
import smp_bus_levels

LAYERS = {"a": "layer_a", "b": "layer_b"}
#: `CBIN` header checksum: little endian CRC-32 of the bytes from `0x2C`. VERIFIED:
#: `cbin/checksum.rs`, 937 of 937 factory files.
CHECKSUM_AT, CHECKSUM_FROM = 0x18, 0x2C
#: ARM ticks the key is held. EMPIRICAL: about 12,900 bus frames, past the 0.2375 s window
#: (`program_rank_chain.BUS_KEY_TICKS`).
KEY_TICKS = 6_500
TOOLS = Path(__file__).resolve().parent
ROOT = TOOLS.parent


def two_layers(program: bytes) -> bool:
    """Both piano layers enabled."""
    return all(v["enabled"] for v in pb.program_piano_layers(program).values())


def solo(program: bytes, layer: str) -> bytes:
    """`program` with the other piano layer switched off and the checksum refreshed."""
    other = LAYERS["b" if layer == "a" else "a"]
    bit = pb.ENABLE_BIT[other]
    out = bytearray(program)
    out[pb.CBIN_HEADER + pb.PIANO_BLOCK[0] + bit // 8] &= 0xFF ^ (0x80 >> bit % 8)
    struct.pack_into("<I", out, CHECKSUM_AT, zlib.crc32(out[CHECKSUM_FROM:]))
    return bytes(out)


def lle_command(args: argparse.Namespace, program: Path, layer: str, work: Path) -> list[str]:
    bus = smp_bus_levels.LAYER_BUS[layer.upper()]
    return [
        sys.executable, str(TOOLS / "arm_dsp_live.py"),
        str(args.fw_dir / "bank0_CODE.bin"), str(args.fw_dir / "bank0_SRAM.bin"),
        "--eeprom", str(args.eeprom), "--program", str(program), "--live", str(args.live),
        "--poll-advance", "64", "--ns4b", str(args.ns4b), "--piano-bind", str(args.ns4b),
        "--chip", f"SMP:0=smp={args.smp}", "--log", str(work), "--out", str(work / "run.json"),
        "--key-ticks", str(KEY_TICKS), "--bus-tap", hex(bus), "--bus-side",
    ]  # fmt: skip


def native_command(args: argparse.Namespace, program: Path, layer: str, out: Path) -> list[str]:
    return [str(args.native), str(args.ns4b), str(program), layer, str(out)]


def measure(path: Path) -> dict:
    """Levels of a bus file, all `None` when it is missing."""
    if not path.exists():
        return {"peak_db": None, "held_rms_db": None}
    return smp_bus_levels.bus_levels(path.read_bytes())


def record(program: str, layer: str, lle: dict, native: dict) -> dict:
    """One output line; `gap_db` is `None` when a side has no held level."""
    a, b = lle.get("held_rms_db"), native.get("held_rms_db")
    gap = None if a is None or b is None else a - b
    return {"program": program, "layer": layer, "lle": lle, "native": native, "gap_db": gap}


def summary(records: list[dict], tolerance_db: float) -> list[str]:
    """`delta = gap(B) - gap(A)` per program, its spread and the programs past `tolerance_db`."""
    gaps: dict[str, dict[str, float | None]] = {}
    for r in records:
        gaps.setdefault(r["program"], {})[r["layer"]] = r["gap_db"]
    deltas = {
        p: g["b"] - g["a"]
        for p, g in gaps.items()
        if g.get("a") is not None and g.get("b") is not None
    }
    lines = [f"programs: {len(gaps)}, with both layers measured: {len(deltas)}"]
    if deltas:
        values = sorted(deltas.values())
        lines.append(
            f"delta gap(B) - gap(A): median {statistics.median(values):+.2f} dB, "
            f"range {values[0]:+.2f} to {values[-1]:+.2f} dB"
        )
    out = {p: d for p, d in deltas.items() if abs(d) > tolerance_db}
    lines.append(f"past +-{tolerance_db} dB: {len(out)}")
    lines += [f"  {p}: {d:+.2f} dB" for p, d in sorted(out.items(), key=lambda x: -abs(x[1]))]
    lines += [f"  not measured: {p}" for p in sorted(set(gaps) - set(deltas))]
    return lines


def run(args: argparse.Namespace, source: Path, layer: str) -> dict:  # pragma: no cover
    """Both sides for one program and layer."""
    name = f"{source.parent.name}/{source.stem}"
    work = args.out / f"{source.parent.name}__{source.stem}__{layer}".replace(" ", "_")
    done = work / "record.json"
    if done.exists():
        return json.loads(done.read_text("utf-8"))
    work.mkdir(parents=True, exist_ok=True)
    program = work / "solo.ns4p"
    program.write_bytes(solo(source.read_bytes(), layer))
    native = work / "native.f32"
    failed = None
    for cmd in (
        lle_command(args, program, layer, work),
        native_command(args, program, layer, native),
    ):
        got = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, check=False)
        if got.returncode:
            failed = got.stderr.strip().splitlines()[-1:] or [f"exit {got.returncode}"]
    out = record(name, layer, measure(work / "smp_bus.f32"), measure(native))
    for scratch in ("smp_flash.npno", "solo.ns4p"):
        (work / scratch).unlink(missing_ok=True)
    if failed:
        return {**out, "error": failed[0]}
    done.write_text(json.dumps(out), "utf-8")
    return out


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - needs the local firmware
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    for flag in ("programs", "ns4b", "fw-dir", "eeprom", "smp", "out"):
        ap.add_argument(f"--{flag}", type=Path, required=True)
    ap.add_argument("--live", type=Path, default=ROOT / "target/release/sharc-live")
    ap.add_argument("--native", type=Path, default=ROOT / "target/release/piano_layer_dry")
    ap.add_argument("--workers", type=int, default=4)
    ap.add_argument("--only", default="", help="substring of Bank/Name")
    ap.add_argument("--tolerance-db", type=float, default=1.0)
    args = ap.parse_args(argv)
    for name in ("programs", "ns4b", "fw_dir", "eeprom", "smp", "out", "live", "native"):
        setattr(args, name, getattr(args, name).resolve())
    programs = [
        p
        for p in sorted(args.programs.rglob("*.ns4p"))
        if args.only in f"{p.parent.name}/{p.stem}" and two_layers(p.read_bytes())
    ]
    jobs = [(p, layer) for p in programs for layer in LAYERS]
    with ThreadPoolExecutor(args.workers) as pool:
        records = list(pool.map(lambda j: run(args, *j), jobs))
    (args.out / "layers.jsonl").write_text("".join(json.dumps(r) + "\n" for r in records), "utf-8")
    print("\n".join(summary(records, args.tolerance_db)))
    return 1 if any("error" in r for r in records) else 0


if __name__ == "__main__":
    sys.exit(main())

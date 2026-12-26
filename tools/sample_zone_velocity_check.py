#!/usr/bin/env python3
"""Which map record does the firmware play a sample note from: does velocity take part?

Takes one case of `sample_pitch_native`, rewrites map records of its sample so that two zones
share the struck key (with split velocity ranges, in both file orders) or the only zone leaves a
velocity gap, and reads the zone pitch word the ARM sends to the SY in the LLE. See
`docs/research/sample-zone-selection.md`.

    python tools/sample_zone_velocity_check.py NATIVE/cases.jsonl LLE_DIR --case N

The inputs name vendor programs and sounds: keep them out of the repository (D20).
"""

from __future__ import annotations

import argparse
import json
import struct
import subprocess
import tempfile
import zlib
from pathlib import Path

import sample_pitch_census as spc

# A `\0map` record is `root, high, low, .., stroke id (u32), 0, vel_min, 0, vel_max`
# (`cbin/sample.rs`); the `u16` record count sits at 0x524 of the chunk payload.
COUNT_AT, RECORDS_AT, SIZE = 0x524, 0x526, 16
ROOT, HIGH, LOW, VEL_LOW, VEL_HIGH = 0, 1, 2, 13, 15
CHECKSUM_AT, CHECKSUM_FROM = 24, 0x2C
KEY = 60


def records_offset(data: bytes, count: int) -> int:
    """File offset of the first map record; `count` is the number of zones the parser found."""
    at = data.index(b"\0map")
    for skip in range(4, 24):
        payload = at + skip
        if data[payload + COUNT_AT : payload + RECORDS_AT] == struct.pack(">H", count):
            return payload + RECORDS_AT
    raise ValueError("no map chunk with that record count")


def read_records(data: bytes, offset: int, count: int) -> list[bytes]:
    return [data[offset + SIZE * i : offset + SIZE * (i + 1)] for i in range(count)]


def rewrite(data: bytes, offset: int, records: list[bytes]) -> bytes:
    """`data` with `records` at `offset` and the container checksum renewed if it had one."""
    out = bytearray(data)
    out[offset : offset + SIZE * len(records)] = b"".join(records)
    stored = data[CHECKSUM_AT : CHECKSUM_AT + 4]
    if stored == struct.pack("<I", zlib.crc32(data[CHECKSUM_FROM:])):
        out[CHECKSUM_AT : CHECKSUM_AT + 4] = struct.pack("<I", zlib.crc32(out[CHECKSUM_FROM:]))
    return bytes(out)


def edit(record: bytes, keys: tuple[int, int], vel: tuple[int, int]) -> bytes:
    out = bytearray(record)
    out[LOW], out[HIGH] = keys
    out[VEL_LOW], out[VEL_HIGH] = vel
    return bytes(out)


def neighbours(records: list[bytes], key: int) -> tuple[int, int, int]:
    """Indices of the zone covering `key` and of the nearest-root zones below and above it."""
    z = next(i for i, r in enumerate(records) if r[LOW] <= key <= r[HIGH])
    by_root = sorted(range(len(records)), key=lambda i: abs(records[i][ROOT] - records[z][ROOT]))
    lower = next(i for i in by_root if records[i][HIGH] < records[z][LOW])
    upper = next(i for i in by_root if records[i][LOW] > records[z][HIGH])
    return z, lower, upper


def variants(records: list[bytes], key: int) -> dict[str, list[bytes]]:
    """`name -> record list`: unchanged, two zones on `key` with split velocities (either side,
    either half soft), the same pair in the other file order, and one zone with a velocity gap."""
    z, lower, upper = neighbours(records, key)
    out = {"stock": list(records)}
    for tag, y in (("lower", lower), ("upper", upper)):
        keys = (min(records[y][LOW], records[z][LOW]), max(records[y][HIGH], records[z][HIGH]))
        own = (records[z][LOW], records[z][HIGH])
        for name, soft, hard in (("soft", (1, 63), (64, 127)), ("hard", (64, 127), (1, 63))):
            changed = list(records)
            changed[y] = edit(records[y], keys, soft)
            changed[z] = edit(records[z], own, hard)
            out[f"{tag}_{name}"] = changed
    swapped = list(out["lower_soft"])
    swapped[z], swapped[lower] = swapped[lower], swapped[z]
    out["lower_soft_swapped"] = swapped
    gap = list(records)
    gap[z] = edit(records[z], (records[z][LOW], records[z][HIGH]), (100, 127))
    out["gap"] = gap
    return out


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("cases", type=Path)
    ap.add_argument("lle_dir", type=Path)
    ap.add_argument("--case", type=int, default=0)
    ap.add_argument("--binary", type=Path, default=Path("target/release/lle_engine_run"))
    ns = ap.parse_args(argv)
    case = json.loads(ns.cases.read_text().splitlines()[ns.case])
    data = Path(case["sample"]).read_bytes()
    offset = records_offset(data, len(case["zones"]))
    records = read_records(data, offset, len(case["zones"]))
    with tempfile.TemporaryDirectory() as tmp:
        image = spc.image_dir(ns.lle_dir, Path(tmp) / "img", Path(case["program"]))
        for name, changed in variants(records, KEY).items():
            sample = Path(tmp) / f"{name}.nsmp4"
            sample.write_bytes(rewrite(data, offset, changed))
            for velocity in (20, 110) if name != "gap" else (20, 64):
                msgs = Path(tmp) / f"{name}_{velocity}"
                cmd = spc.command(ns.binary.resolve(), image, str(sample), KEY, velocity, msgs)
                done = subprocess.run(cmd, capture_output=True, text=True, timeout=900, check=True)
                voices = spc.lle_voices(done.stdout, (msgs / "sy.msgs").read_text())
                print(name, velocity, sorted({f"{v['word']:08x}" for v in voices}), flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

#!/usr/bin/env python3
"""Where the firmware puts a sample layer's PITCH coarse and fine values, asked of the LLE.

Takes a plain case of `sample_pitch_native` (one SAMPLE layer A, no Unison, octave 0, no tune),
writes a coarse and a fine value into the program, and compares the voice with two runs of the
unchanged program: the same key, and the key moved by the coarse semitones. See
`docs/research/sample-pitch-census.md`.

    python tools/sample_tune_check.py NATIVE/cases.jsonl LLE_DIR --slug SLUG

The inputs name vendor programs and sounds: keep them out of the repository (D20).
"""

from __future__ import annotations

import argparse
import concurrent.futures as cf
import json
import struct
import subprocess
import tempfile
import zlib
from collections.abc import Callable
from pathlib import Path

import sample_pitch_census as spc

# Byte 48 (CBIN header) + 327 is the synth section; layer A's sound block starts 1472 bits in,
# with FINE (7 bits, signed) at +56 and COARSE (6 bits, signed) at +63 (`cbin/synth_preset.rs`).
SOUND_A = (48 + 327) * 8 + 1472
FINE, COARSE = (SOUND_A + 56, 7), (SOUND_A + 63, 6)
CHECKSUM_AT, CHECKSUM_FROM = 24, 0x2C
# (coarse, fine, key): both signs, both together, and two splits of the same total
VARIANTS = [
    (7, 0, 28),
    (7, 0, 36),
    (-5, 0, 40),
    (0, 50, 28),
    (0, -30, 36),
    (7, 50, 36),
    (7, -30, 28),
    (-5, 30, 40),
    (7, -50, 36),
    (6, 50, 36),
]


def read_field(program: bytes, field: tuple[int, int]) -> int:
    pos, width = field
    value = 0
    for i in range(pos, pos + width):
        value = value << 1 | program[i // 8] >> (7 - i % 8) & 1
    return value - (1 << width) if value >> (width - 1) else value


def set_tune(program: bytes, coarse: int, fine: int) -> bytes:
    """`program` with layer A's coarse and fine values, its checksum renewed."""
    out = bytearray(program)
    for (pos, width), value in ((COARSE, coarse), (FINE, fine)):
        for k in range(width):
            i, bit = pos + k, value >> (width - 1 - k) & 1
            out[i // 8] = out[i // 8] & ~(1 << (7 - i % 8)) | bit << (7 - i % 8)
    crc = zlib.crc32(bytes(out[CHECKSUM_FROM:]))
    out[CHECKSUM_AT : CHECKSUM_AT + 4] = crc.to_bytes(4, "little")
    return bytes(out)


def as_float(word: int) -> float:
    return struct.unpack(">f", word.to_bytes(4, "big"))[0]


def verdict(voice: dict, same: dict, shifted: dict, fine: int) -> tuple[bool, bool]:
    """`(entry is that of the shifted key, zone word is that of the key scaled by the fine)`."""
    ratio = as_float(voice["word"]) / as_float(same["word"])
    return voice["entry"] == shifted["entry"], abs(ratio - 2.0 ** (-fine / 1200.0)) < 1e-4


def check(base: bytes, run: Callable[[bytes, int], dict]) -> tuple[list[str], int]:
    """One line per variant and the number that did not match. `run` gives the voice of a key."""
    keys = sorted({k for coarse, _, key in VARIANTS for k in (key, key + coarse)})
    with cf.ThreadPoolExecutor(4) as pool:
        plain = dict(zip(keys, pool.map(lambda k: run(base, k), keys), strict=True))
        voices = pool.map(lambda v: run(set_tune(base, v[0], v[1]), v[2]), VARIANTS)
    lines, failed = [], 0
    for (coarse, fine, key), voice in zip(VARIANTS, voices, strict=True):
        entry, word = verdict(voice, plain[key], plain[key + coarse], fine)
        failed += not (entry and word)
        lines.append(
            f"coarse {coarse:+d} fine {fine:+d} key {key}: entry 0x{voice['entry']:x}"
            f" ({'ok' if entry else 'NOT'} key {key + coarse}),"
            f" zone word 0x{voice['word']:08x} ({'ok' if word else 'NOT'} fine)"
        )
    return lines, failed


def lle_runner(binary: Path, lle_dir: Path, case: dict) -> Callable[[bytes, int], dict]:
    def run(program: bytes, key: int) -> dict:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / Path(case["program"]).name
            path.write_bytes(program)
            image = spc.image_dir(lle_dir, Path(tmp) / "img", path)
            msgs = Path(tmp) / "msgs"
            cmd = spc.command(binary, image, case["sample"], key, 100, msgs)
            done = subprocess.run(cmd, capture_output=True, text=True, timeout=900, check=True)
            voices = spc.lle_voices(done.stdout, (msgs / "sy.msgs").read_text())
        if len(voices) != 1:
            raise SystemExit(f"key {key}: {len(voices)} voices, the case must sound one")
        return voices[0]

    return run


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("cases", type=Path)
    ap.add_argument("lle_dir", type=Path)
    ap.add_argument("--slug", required=True)
    ap.add_argument("--binary", type=Path, default=Path("target/release/lle_engine_run"))
    ns = ap.parse_args(argv)
    cases = [json.loads(line) for line in ns.cases.read_text().splitlines() if line]
    case = next(c for c in cases if c["slug"] == ns.slug)
    base = Path(case["program"]).read_bytes()
    if (read_field(base, COARSE), read_field(base, FINE)) != (0, 0):
        raise SystemExit(f"{ns.slug} already has a tune on layer A")
    lines, failed = check(base, lle_runner(ns.binary, ns.lle_dir, case))
    print("\n".join(lines))
    print(f"{len(VARIANTS) - failed} of {len(VARIANTS)} variants as expected")
    return int(failed > 0)


if __name__ == "__main__":
    raise SystemExit(main())

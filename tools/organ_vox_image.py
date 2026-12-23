#!/usr/bin/env python3
# ruff: noqa: E501
"""Start state and sine-bank data of the Vox post stage `0x12272D`, read from the PNO image.

Reads the words that `crates/nord-core/src/organ/vox_data.rs` loads from the user's OS update file
(84 note start phases, the LFO start phase, the 36-sine bank: ladder, gains, start phases,
polynomial, bucket pairs) from a local core 1 SRAM image and checks the closed forms. Nothing is
written to the repository (D128).

    python tools/ns4_dsp_images.py target/fw_unpacked/bank0_CODE.bin --out DSP
    python tools/ns4_dsp_ldr.py DSP/dsp_image_1_PNO.bin --sram SRAM
    python tools/organ_vox_image.py check SRAM/core1_sram.bin

Result of `check` (docs/research/organ-vox-start-state.md): the sine ladder is
`0x1AE89F99 2^(j/12)` for j < 24 (max error 1 count) and the gains and start phases are constant per
octave group; the 84 note start phases are not a closed form.
"""

from __future__ import annotations

import argparse
import struct
import sys
from pathlib import Path

STATE, SINE_PH, LADDER, GAINS, BASE_IN = 0xE2B14, 0xE2B98, 0xE2C8E, 0xE2BBC, 0xE2BE0
CONSTS, BUCKET_PAIRS, LFO = 0xE2CB4, 0x95E22, 0xE21F0
NOTES, SINES = 84, 36
LADDER_BASE = 0x1AE89F99


def dm_words(sram: bytes, addr: int, n: int) -> list[int]:
    """`n` normal word DM words from `addr` of a flat core 1 SRAM image (byte `4 * address`)."""
    return list(struct.unpack_from(f"<{n}I", sram, 4 * addr))


def f32(word: int) -> float:
    return struct.unpack("<f", struct.pack("<I", word))[0]


def ladder_ratio(words: list[int]) -> list[float]:
    """Image ladder over the closed form `LADDER_BASE 2^(j/12)` (1.0 where the form holds)."""
    return [w / (LADDER_BASE * 2 ** (j / 12)) for j, w in enumerate(words)]


def load(sram: bytes) -> dict[str, list[int]]:
    return {
        "phases": dm_words(sram, STATE, NOTES),
        "lfo": dm_words(sram, LFO, 2),
        "sine_ph": dm_words(sram, SINE_PH, SINES),
        "ladder": dm_words(sram, LADDER, SINES),
        "gains": dm_words(sram, GAINS, SINES),
        "consts": dm_words(sram, CONSTS, 12),
        "base": dm_words(sram, BASE_IN, 2),
        "pairs": dm_words(sram, BUCKET_PAIRS, 36),
    }


def bucket_of(j: int) -> int:
    """Bucket (0..11) of sine `j`: `BI[j >> 1] + (j & 1)` with the image pair table."""
    return [0, 2, 4, 6, 8, 10, 0, 2, 4, 6, 8, 10, 0, 2, 4, 6, 0, 2][j >> 1] + (j & 1)


def cmd_check(d: dict[str, list[int]]) -> int:
    r = ladder_ratio(d["ladder"])
    print("ladder / closed form, j < 24: max error", max(abs(x - 1) for x in r[:24]))
    print(
        "j 24..31:",
        sorted({round(x, 4) for x in r[24:32]}),
        "j 32..35:",
        [round(x, 4) for x in r[32:]],
    )
    print("sine phases per group:", {hex(w) for w in d["sine_ph"]})
    print("gains:", sorted({round(f32(w), 5) for w in d["gains"]}))
    print(
        "poly:",
        [f32(d["consts"][i]) for i in (4, 6, 8, 10)],
        "floor scale",
        d["consts"][0],
        "offset",
        f32(d["consts"][2]),
    )
    print("lfo start:", [hex(w) for w in d["lfo"]], "base:", [hex(w) for w in d["base"]])
    print("bucket map:", [bucket_of(j) for j in range(36)])
    nz = sum(1 for w in d["phases"] if w)
    print("note phases non-zero:", nz, "of", NOTES)
    return 0


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - thin CLI
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("cmd", choices=("check",))
    ap.add_argument("image")
    ns = ap.parse_args(argv)
    return cmd_check(load(Path(ns.image).read_bytes()))


if __name__ == "__main__":
    sys.exit(main())

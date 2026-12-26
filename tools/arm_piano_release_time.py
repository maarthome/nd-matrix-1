#!/usr/bin/env python3
"""The piano release time law (D1408) on the ARM of OS v1.66, checked by patching the codes.

The release codes of a factory sound are overwritten in memory: the stroke records with one
value, the Soft Release field with another, the per-key table with a third. The `F16` decay
word the ARM then writes at a plain key release says which field it read and which time the
code means. Exits non-zero when a run does not give the law of its expected field.

    uv run --with unicorn --with capstone python tools/arm_piano_release_time.py \
        target/fw_unpacked/bank0_CODE.bin target/fw_unpacked/bank0_SRAM.bin \
        --cache target/keydown.snap --ns4b <backup> \
        --npno "Piano/Grand/Velvet Grand Med 6.1.npno" [--code 30 --code 70]
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

# File layout (VERIFIED, `piano/npno_level.rs` parses the same fields).
CLASS_BYTE = 0x44
KEY_CODES = 0x238
RECORD_COUNT = 0x64C
RECORDS = 0x75E
RECORD_LEN = 0x76
CODE_FIELD = 0x72
# Classes that read the code of the stroke record; the others read the per-key table.
RECORD_CLASSES = (1, 2, 3, 5, 6)
# The longest time the ARM writes: `F16` stops at 0.9999979 from about code 100 on.
MAX_TAU_MS = 21475.0
# The time the ARM gives a voice it damps before a new note (not the release under test).
DAMP_TAU_MS = 2.21
# The ARM is shorter than the law at high codes: under 0.5 % at codes 41..58, 1.4 % at 77, 2.2 %
# at 83 (runs of OS v1.66). Factory codes run from 13 to 77.
TOLERANCE = 0.025
# The three patched fields differ by this many code steps, so their times cannot be confused.
STEP = 3
# The factory range and points inside it. A per-key code of 106 gave no release write at all.
DEFAULT_CODES = (13, 30, 46, 55, 70, 77)


def law_tau_ms(code: int) -> float:
    """`44 ms * 2^((code - 46) / 6)`, saturating where the ARM does."""
    return min(44.0 * 2.0 ** ((code - 46) / 6.0), MAX_TAU_MS)


def patched_codes(code: int) -> dict[str, int]:
    """The value written into each field for the test `code`."""
    return {"record": code, "soft": code + STEP, "key": code + 2 * STEP}


def patch_release_codes(npno: bytes, code: int) -> bytes:
    """`npno` with every stroke record and the per-key table overwritten."""
    values = patched_codes(code)
    out = bytearray(npno)
    total = int.from_bytes(out[RECORD_COUNT : RECORD_COUNT + 2], "big")
    for i in range(total):
        at = RECORDS + RECORD_LEN * i + CODE_FIELD
        out[at] = values["record"]
        out[at + 1] = values["soft"]
    out[KEY_CODES : KEY_CODES + 128] = bytes([values["key"]]) * 128
    return bytes(out)


def expected_field(sound_class: int, soft: bool) -> str:
    """The field the port reads for an exponential release."""
    if soft:
        return "soft"
    return "record" if sound_class in RECORD_CLASSES else "key"


def release_tau_ms(taus: list[float]) -> float | None:
    """The note's release time among the release events of a note-off."""
    rest = [t for t in taus if abs(t - DAMP_TAU_MS) > 0.01]
    return max(rest) if rest else None


def verdict(observed: float | None, code: int, field: str) -> bool:
    """True when the observed time is the law of the field's patched code."""
    want = law_tau_ms(patched_codes(code)[field])
    return observed is not None and abs(observed - want) <= TOLERANCE * want


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - thin CLI over the rig
    import arm_keydown as kd
    import arm_piano_keyup as ku
    import arm_piano_load as pl

    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("image", type=Path)
    ap.add_argument("sram", type=Path, nargs="?")
    ap.add_argument("--cache", type=Path)
    ap.add_argument("--ns4b", type=Path, required=True)
    ap.add_argument("--npno", required=True, help="an exponential release sound with soft data")
    ap.add_argument("--code", type=int, action="append", help="codes to test (0..249)")
    ap.add_argument("--note", type=int, default=60)
    ns = ap.parse_args(argv)
    raw = pl.read_npno(ns.ns4b, ns.npno)
    failed = 0
    print("code,soft_release,field,field_code,law_ms,arm_ms,ok")
    for code in ns.code or DEFAULT_CODES:
        for soft in (False, True):
            rig = kd.build_rig(ns.image, ns.sram, ns.cache)
            image = pl.device_image(patch_release_codes(raw, code), "Library.npno")
            pl.LibraryStub({1: image}, pl.KIND_FULL).install(rig.emu)
            pl.load_sound(rig.emu, pl.managers(rig.emu)[0], 1)
            pl.select_sound(rig.emu, 1)
            pl.install_dsp_ready(rig.emu)
            ku.apply_soft_release(rig.emu, pl.CORE0, soft)
            rig.tick(2)
            ku.install_spin_skip(rig.emu, [])
            rig.send(bytes([0x90, ns.note, 90]))
            rig.tick(200)
            rig.send(bytes([0x80, ns.note, 0]))
            events = ku.events(ku.decode_writes(rig.tick(600)))
            got = release_tau_ms([e.tau_ms for e in events if e.kind == "release" and e.tau_ms])
            field = expected_field(raw[CLASS_BYTE], soft)
            ok = verdict(got, code, field)
            failed += not ok
            used = patched_codes(code)[field]
            print(f"{code},{int(soft)},{field},{used},{law_tau_ms(used):.2f},{got},{int(ok)}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())

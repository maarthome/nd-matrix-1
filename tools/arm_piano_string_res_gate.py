#!/usr/bin/env python3
"""The String Res gate of file byte `0x54B` (D1373) on the ARM of OS v1.66.

Plays two notes on a factory sound with the layer's String Res on and off, with the byte as in
the file and patched, and counts the calls of the gated job `0xC00AE174`. Exits non-zero unless
the job runs exactly when String Res is on and the byte is not zero.

    uv run --with unicorn --with capstone python tools/arm_piano_string_res_gate.py \
        target/fw_unpacked/bank0_CODE.bin target/fw_unpacked/bank0_SRAM.bin \
        --cache target/keydown.snap --ns4b <backup> \
        --npno "Piano/Clavinet/Clavinet D6  6.1.npno"
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

# File byte of the gate (VERIFIED, `piano/npno_level/fw_facts.rs`).
GATE_BYTE = 0x54B
# The gate compares `sound + 0x641C` and then calls the job (listing, D1373).
JOB = 0xC00AE174
# Layer core bytes: String Res as the note-on and the gate read it.
STRING_RES_FLAGS = (0x2C7, 0x352)
# (byte patched into the file or None, String Res on)
CASES = ((None, True), (0, True), (1, True), (None, False), (1, False))


def expected_call(file_byte: int, patch: int | None, string_res: bool) -> bool:
    """Whether the gate should let the job run."""
    byte = file_byte if patch is None else patch
    return string_res and byte != 0


def patch_gate(npno: bytes, patch: int | None) -> bytes:
    """`npno` with the gate byte replaced, or unchanged for `None`."""
    if patch is None:
        return npno
    out = bytearray(npno)
    out[GATE_BYTE] = patch
    return bytes(out)


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - thin CLI over the rig
    import arm_keydown as kd
    import arm_piano_load as pl

    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("image", type=Path)
    ap.add_argument("sram", type=Path, nargs="?")
    ap.add_argument("--cache", type=Path)
    ap.add_argument("--ns4b", type=Path, required=True)
    ap.add_argument("--npno", required=True, action="append")
    ns = ap.parse_args(argv)
    failed = 0
    print("npno,file_byte,patch,string_res,job_calls,ok")
    for name in ns.npno:
        raw = pl.read_npno(ns.ns4b, name)
        for patch, string_res in CASES:
            rig = kd.build_rig(ns.image, ns.sram, ns.cache)
            image = pl.device_image(patch_gate(raw, patch), "Library.npno")
            pl.LibraryStub({1: image}, pl.KIND_FULL).install(rig.emu)
            pl.load_sound(rig.emu, pl.managers(rig.emu)[0], 1)
            pl.select_sound(rig.emu, 1)
            pl.install_dsp_ready(rig.emu)
            rig.tick(2)
            calls: list[int] = []
            rig.emu.uc.hook_add(
                rig.emu._u.UC_HOOK_CODE, lambda *_: calls.append(1), begin=JOB, end=JOB
            )
            for offset in STRING_RES_FLAGS:
                rig.emu.uc.mem_write(pl.CORE0 + offset, bytes([string_res]))
            for note in (48, 60):
                rig.send(bytes([0x90, note, 100]))
                rig.tick(300)
            for note in (48, 60):
                rig.send(bytes([0x80, note, 0]))
                rig.tick(300)
            ok = bool(calls) == expected_call(raw[GATE_BYTE], patch, string_res)
            failed += not ok
            shown = "" if patch is None else patch
            print(f"{name},{raw[GATE_BYTE]},{shown},{int(string_res)},{len(calls)},{int(ok)}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())

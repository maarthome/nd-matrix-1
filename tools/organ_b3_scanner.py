#!/usr/bin/env python3
"""The B3 vibrato / chorus words per program type, against the ARM and the DSP oracle.

`docs/research/organ-scanner-firmware.md`. The ARM routine `0xC00CA950` programs the scanner of the
B3 processor `0x121E2B` for the type `0..5` (V1, C1, V2, C2, V3, C3): nine delay line taps, the dry
gain and four biquad sections, read from five tables of the image (never tracked, D128).

* `arm CODE SRAM` calls the routine in the emulator for the six types and compares every word with
  `type_words` (the table reading the Rust stage does);
* `golden CODE IMAGE SCRIPT OUT` runs `sharc-chain` (generator + B3 processor) on the key-down
  `SCRIPT` with the words of each type and writes one output hash per type.

    python tools/organ_b3_scanner.py arm target/fw_unpacked/bank0_CODE.bin \
        target/fw_unpacked/bank0_SRAM.bin
    python tools/organ_b3_scanner.py golden target/fw_unpacked/bank0_CODE.bin core1_sram.bin \
        b3_m0.script docs/research/data/b3-fw-scanner-golden.csv --exe target/release/sharc-chain
"""

from __future__ import annotations

import argparse
import struct
import sys
import tempfile
from pathlib import Path

LOAD_BASE = 0xC000_0000
# VERIFIED (v1.66 listing, research s2): the routine and the tables its `switch` loads
APPLY_TYPE = 0xC00C_A950
TAPS = {0: 0xC02B_05F8, 1: 0xC02B_061C, 2: 0xC02B_0640}  # keyed by the depth 1..3 (index 0..2)
CHORUS_SECTIONS = 0xC02B_0538
VIBRATO_SECTIONS = 0xC02B_0598
# VERIFIED: the literal `0x599999` (chorus) and `0` (vibrato) passed to `0xC022DEC0`, Q23
CHORUS_DRY_Q23 = 0x59_9999
# object fields the routine reads (VERIFIED listing)
SLOT_FIELD, TYPE_FIELD = 0x30, 0x74
# DM words of record slot 0 of the processor (VERIFIED: `I2` of the record list is 0xB45CE)
BLOCK = 0xB_45CE
DRY_GAIN_WORD = BLOCK + 0x0C
TAP_WORDS = BLOCK + 0x10
ENABLE_WORD, UNMUTE_WORD = 0xB_44AE, 0xB_44B0
# VERIFIED (`b3-vibrato-tail.md` s4): `0x7FFFFF` through `0xC001FF18`
ENABLE_BITS = 0x3F7F_FFFE
CALLS = 2000
FNV_OFFSET, FNV_PRIME = 0xCBF2_9CE4_8422_2325, 0x0000_0100_0000_01B3


def q23_bits(value: int) -> int:
    """`f32` bits of a signed Q23 word, truncated toward zero as the ARM conversion does."""
    signed = value - (1 << 32) if value & 0x8000_0000 else value
    if signed == 0:
        return 0
    sign, mag = (0x8000_0000, -signed) if signed < 0 else (0, signed)
    top = mag.bit_length() - 1
    mantissa = (mag << (23 - top)) if top <= 23 else (mag >> (top - 23))
    return sign | ((top - 23 + 127) << 23) | (mantissa & 0x7F_FFFF)


def words_at(code: bytes, address: int, count: int) -> list[int]:
    return list(struct.unpack_from(f"<{count}I", code, address - LOAD_BASE))


def type_words(code: bytes, kind: int) -> dict[int, int]:
    """`DM address: bits` the ARM sends for vibrato type `0..5` to record slot 0."""
    if not 0 <= kind <= 5:
        raise ValueError(f"vibrato type {kind}")
    chorus = kind % 2 == 1
    out = dict(zip(range(TAP_WORDS, TAP_WORDS + 9), words_at(code, TAPS[kind // 2], 9)))
    out[DRY_GAIN_WORD] = q23_bits(CHORUS_DRY_Q23 if chorus else 0)
    table = words_at(code, CHORUS_SECTIONS if chorus else VIBRATO_SECTIONS, 24)
    for section in range(4):
        base = BLOCK + (-18 if section < 2 else -4) + section % 2
        b0, b1, b2, _a0, a1, a2 = table[6 * section : 6 * section + 6]
        for k, value in enumerate((b0, b1, b2, a1, a2)):
            out[base + 2 * k] = q23_bits(value)
    return out


def script_lines(words: dict[int, int]) -> str:
    """`sharc-chain --script` lines of the words plus the vibrato switch of slot 0."""
    all_words = {**words, ENABLE_WORD: ENABLE_BITS, UNMUTE_WORD: 0x3F80_0000}
    return "".join(f"0 {a:#x} {v:#010x}\n" for a, v in sorted(all_words.items()))


def fnv(values: list[int]) -> int:
    h = FNV_OFFSET
    for v in values:
        for byte in v.to_bytes(4, "little"):
            h = ((h ^ byte) * FNV_PRIME) & 0xFFFF_FFFF_FFFF_FFFF
    return h


def golden_lines(rows: list[tuple[str, int]]) -> str:
    head = f"# type,fnv1a64 of DM 0xC00EA and 0xC00EC over {CALLS} oracle calls (chord 60 64 67)\n"
    return head + "".join(f"{name},{h:#018x}\n" for name, h in rows)


def cmd_arm(a: argparse.Namespace) -> int:  # pragma: no cover - needs the firmware
    import arm_emu as ae

    code = a.code.read_bytes()
    emu = ae.load_firmware(a.code, a.sram)
    ae.run_static_init(emu)
    emu.guard_null_calls()
    fake = 0x6000_0000
    emu.uc.mem_map(fake, 0x1000)
    bad = 0
    for kind in range(6):
        emu.write32(fake + SLOT_FIELD, 0)
        emu.write32(fake + TYPE_FIELD, kind)
        emu.clear_messages()
        emu.call(APPLY_TYPE, fake, max_insns=500_000)
        sent = {m.dm_word: m.word2 for m in emu.messages if m.core == 1}
        want = type_words(code, kind)
        diff = sorted(k for k in set(sent) | set(want) if sent.get(k) != want.get(k))
        print(f"type {kind}: {len(sent)} words sent, {len(diff)} differ {[hex(k) for k in diff]}")
        bad += bool(diff)
    return 1 if bad else 0


def cmd_golden(a: argparse.Namespace) -> int:  # pragma: no cover - runs the oracle
    import organ_bass_fw_gen as gen
    import organ_replay as rp

    code = a.code.read_bytes()
    base = a.script.read_text(encoding="utf-8")
    rows = []
    for name, kind in [("off", None), *[(str(k), k) for k in range(6)]]:
        with tempfile.TemporaryDirectory() as t:
            script = Path(t) / "type.script"
            extra = "" if kind is None else script_lines(type_words(code, kind))
            script.write_text(base + extra, encoding="utf-8")
            run = gen.chain_args(
                argparse.Namespace(
                    proc_model="b3",
                    exe=a.exe,
                    image=a.image,
                    script=str(script),
                    dump=None,
                )
            )
            want, _mem = rp.oracle_calls(run, CALLS)
        rows.append((name, fnv([w for row in want.tolist() for w in (row[0], row[2])])))
        print(*rows[-1])
    a.out.write_text(golden_lines(rows), encoding="utf-8", newline="\n")
    return 0


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("arm")
    s.add_argument("code", type=Path)
    s.add_argument("sram", type=Path)
    s = sub.add_parser("golden")
    s.add_argument("code", type=Path)
    s.add_argument("image")
    s.add_argument("script", type=Path)
    s.add_argument("out", type=Path)
    s.add_argument("--exe", default="sharc-chain")
    return p


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - thin CLI
    a = build_parser().parse_args(argv)
    return {"arm": cmd_arm, "golden": cmd_golden}[a.cmd](a)


if __name__ == "__main__":
    sys.exit(main())

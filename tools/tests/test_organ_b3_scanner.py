import struct

import organ_b3_scanner as scan
import pytest


def synthetic_code() -> bytes:
    """An image with made up tables: taps `3 * slot + depth`, section `b0` 1.0 / 0.5, rest 0.

    No list here may equal a firmware tap table (D128).
    """
    code = bytearray(scan.TAPS[2] - scan.LOAD_BASE + 36)
    for depth, address in scan.TAPS.items():
        struct.pack_into(
            "<9I", code, address - scan.LOAD_BASE, *(3 * slot + depth for slot in range(9))
        )
    for address, b0 in ((scan.VIBRATO_SECTIONS, 0x80_0000), (scan.CHORUS_SECTIONS, 0x40_0000)):
        for section in range(4):
            struct.pack_into("<I", code, address - scan.LOAD_BASE + 24 * section, b0)
    return bytes(code)


def f32(bits: int) -> float:
    return struct.unpack("<f", struct.pack("<I", bits))[0]


def test_q23_words_become_floats_truncated_toward_zero():
    assert scan.q23_bits(0) == 0
    assert f32(scan.q23_bits(0x80_0000)) == 1.0
    assert scan.q23_bits(scan.CHORUS_DRY_Q23) == 0x3F33_3332
    assert f32(scan.q23_bits(0xFFC0_0000)) == -0.5
    # 25 significant bits: the last one is dropped, on both signs
    assert f32(scan.q23_bits(0x0100_0001)) == 2.0
    assert f32(scan.q23_bits(0xFEFF_FFFF)) == -2.0


def test_types_pick_depth_taps_and_vibrato_or_chorus_sections():
    code = synthetic_code()
    for kind in range(6):
        words = scan.type_words(code, kind)
        assert len(words) == 30
        chorus = kind % 2 == 1
        assert words[scan.TAP_WORDS + 8] == 24 + kind // 2
        assert (words[scan.DRY_GAIN_WORD] != 0) == chorus
        assert f32(words[scan.BLOCK - 18]) == (0.5 if chorus else 1.0)
    with pytest.raises(ValueError):
        scan.type_words(code, 6)


def test_script_lines_add_the_switch_words():
    text = scan.script_lines({scan.DRY_GAIN_WORD: 5})
    assert f"0 {scan.ENABLE_WORD:#x} {scan.ENABLE_BITS:#010x}\n" in text
    assert f"0 {scan.UNMUTE_WORD:#x} 0x3f800000\n" in text
    assert f"0 {scan.DRY_GAIN_WORD:#x} 0x00000005\n" in text


def test_hash_and_golden_text():
    assert scan.fnv([]) == scan.FNV_OFFSET
    assert scan.fnv([1]) != scan.fnv([2])
    lines = scan.golden_lines([("off", 1), ("0", 2)]).splitlines()
    assert lines[0].startswith("#")
    assert lines[1:] == ["off,0x0000000000000001", "0,0x0000000000000002"]

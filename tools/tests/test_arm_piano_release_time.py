"""Unit tests for tools/arm_piano_release_time.py (no firmware, no unicorn)."""

from __future__ import annotations

import arm_piano_release_time as rt


def test_the_law_doubles_every_six_codes_and_saturates() -> None:
    assert rt.law_tau_ms(46) == 44.0
    assert rt.law_tau_ms(52) == 88.0
    assert rt.law_tau_ms(255) == rt.MAX_TAU_MS


def test_patching_writes_the_three_fields_only() -> None:
    raw = bytearray(rt.RECORDS + 2 * rt.RECORD_LEN + 4)
    raw[rt.RECORD_COUNT + 1] = 2
    out = rt.patch_release_codes(bytes(raw), 40)
    for i in range(2):
        at = rt.RECORDS + i * rt.RECORD_LEN + rt.CODE_FIELD
        assert out[at : at + 2] == bytes([40, 43])
    assert out[rt.KEY_CODES : rt.KEY_CODES + 128] == bytes([46]) * 128
    assert sum(a != b for a, b in zip(raw, out)) == 2 * 2 + 128


def test_each_class_and_switch_reads_its_own_field() -> None:
    assert rt.expected_field(5, False) == "record"
    assert rt.expected_field(15, False) == "key"
    assert rt.expected_field(15, True) == "soft"


def test_the_verdict_needs_the_time_of_the_expected_field() -> None:
    assert rt.release_tau_ms([2.206, 44.02]) == 44.02
    assert rt.release_tau_ms([2.206]) is None
    assert rt.verdict(44.02, 46, "record")
    assert not rt.verdict(44.02, 46, "key")
    assert not rt.verdict(None, 46, "record")

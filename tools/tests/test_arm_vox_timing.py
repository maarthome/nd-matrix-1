"""Tests of tools/arm_vox_timing.py: the histogram and time helpers (no firmware)."""

import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import arm_vox_timing as t  # noqa: E402


def test_group_gaps_counts_the_first_tick_and_both_gaps():
    got = t.group_gaps([[(3, 1), (17, 2), (47, 1)], [(4, 3), (34, 1)]])
    assert got == {"t1": {3: 1, 4: 1}, "t2_minus_t1": {14: 1, 0: 1}, "t3_minus_t2": {30: 2}}


def test_group_gaps_rejects_a_key_without_four_messages():
    with pytest.raises(ValueError):
        t.group_gaps([[(3, 1)]])


def test_microseconds_at_456_mhz():
    assert t.microseconds(456, 1.0) == pytest.approx(1.0)
    assert t.microseconds(3040, 1.5) == pytest.approx(10.0)


def test_common_gap_skips_same_tick_repeats():
    assert t.common_gap([4, 4, 6, 8, 8, 10, 40]) == 2
    assert t.common_gap([7]) == 0


def test_list_entries_reads_id_period_function_and_mode():
    mem = {0x100: 1, 0x108: 25, 0x108 + 8: 24, 0x108 + 28: 0xC022430C, 0x108 + 32: 1}
    got = t.list_entries(lambda a: mem.get(a, 0), 0x100)
    assert got == [{"id": 25, "fn": "0xc022430c", "period_ticks": 24, "mode": 1}]

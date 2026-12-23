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

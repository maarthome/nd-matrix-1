"""Tests of tools/fx_delay_fade.py: the weight law, the poked words and the mix check."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import fx_delay_fade as fade  # noqa: E402
import fx_delay_level as level  # noqa: E402


def test_expected_weight_steps_by_thirty_and_saturates():
    assert [fade.expected_weight(n) for n in (0, 1, 1092, 1093, 5000)] == [
        0,
        30,
        32760,
        32768,
        32768,
    ]


def test_poke_words_set_both_taps_and_fill_the_ring_below_the_write_pointer():
    words = fade.poke_words(16.0, 30.199293, 20.0, 40.0)
    assert words[level.CTX + 0x15] == level.bits(20.0)
    assert words[level.CTX + 0x16] == level.bits(40.0)
    assert words[level.CTX + 0x17] == words[level.CTX + 0x18] == level.bits(16.0)
    assert level.ORGAN_LINE - 1 in words and level.ORGAN_LINE not in words


def test_mix_error_is_zero_for_a_linear_mix_and_large_otherwise():
    ends = {0: [1.0, -2.0], fade.FULL: [3.0, 2.0]}
    assert fade.mix_error(ends | {fade.FULL // 2: [2.0, 0.0]}) == 0.0
    assert fade.mix_error(ends | {fade.FULL // 2: [2.0, 1.0]}) == 1.0

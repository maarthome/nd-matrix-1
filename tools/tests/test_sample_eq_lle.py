"""Pure logic of `sample_eq_lle.py` on synthetic rows (the SHARC run needs the local firmware)."""

import math

import arm_swept_bank_law as bank
import pytest
import sample_eq_lle as eq


def rows_for(k_cut, k_boost, q_cut, q_boost, f_cut, f_boost):
    return [[v] * bank.STEPS for v in (k_cut, k_boost, q_cut, q_boost, f_cut, f_boost)]


def test_unpack_short_inverts_the_arm_packing():
    for x in (1.0, -1.0, 0.3125, 1.9375, 3.5, 0.1005859375):
        assert eq.unpack_short(bank.short_float(x)) == x


def test_blend_runs_on_the_float_bit_patterns():
    assert eq.blend(2.0, 6.0, 0) == 2.0
    assert eq.blend(2.0, 6.0, 0x7FFF_FFFF) == pytest.approx(6.0, abs=1e-6)
    # a quarter of the way in bits is 2.75, not the linear 3.0 (sample-style-chunk, velocity 64)
    assert eq.blend(2.0, 6.0, 0x2000_0000) == pytest.approx(2.75, abs=1e-6)


def test_the_sign_of_gain_minus_one_picks_the_rows():
    rows = rows_for(2.0, 0.5, 1.5, 0.25, 0.1, 0.2)
    assert eq.select(rows, 0, 3.0) == eq.Coefficients(1.0, -0.25, eq.f32(0.2))
    assert eq.select(rows, 0, 0.5) == eq.Coefficients(-1.0, -1.5, eq.f32(0.1))
    assert eq.select(rows, 0, 1.0).band_gain == 0.0


def test_step_is_the_chamberlin_filter_of_the_loop():
    c = eq.Coefficients(1.0, -1.0, 0.5)
    y1, band, low = eq.step(1.0, c, 0.0, 0.0)
    assert (y1, band, low) == (1.5, 0.5, 0.0)
    y2, band, low = eq.step(1.0, c, band, low)
    assert (y2, band, low) == (1.625, 0.625, 0.25)


@pytest.mark.parametrize("gain_db", [12.0, -12.0])
def test_peak_gain_is_the_blend_gain_when_k_equals_q(gain_db):
    f = 2 * math.sin(math.pi * 1000 / eq.FRAME_RATE)
    rows = rows_for(1.0, 1.0, 1.0, 1.0, f, f)
    hz, db = eq.peak(eq.select(rows, 0, 10 ** (gain_db / 20)))
    assert db == pytest.approx(gain_db, abs=0.2)
    assert hz == pytest.approx(1000, rel=0.1)


def test_centre_frequency_spans_the_arm_law():
    assert eq.centre_hz(0) == pytest.approx(65.0)
    assert eq.centre_hz(127) == pytest.approx(8000.0, rel=1e-6)


def test_error_is_relative_with_a_floor():
    assert eq.error(eq.bits(2.0), 2.0) == 0.0
    assert eq.error(eq.bits(0.002), 0.001) == pytest.approx(0.1, rel=1e-4)


def test_parse_dumps_reads_the_sharc_run_lines():
    text = "steps 1\nDM(0xc80e0..): 0 3f800000\nDM(0xc81f0..): a\n"
    assert eq.parse_dumps(text) == {0xC80E0: [0, 0x3F800000], 0xC81F0: [10]}

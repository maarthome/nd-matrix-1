import pytest
import synth_lfo_law as law


def test_signed_reads_the_word_as_int32():
    assert law.signed(0x7FFFFFFF) == 2**31 - 1
    assert law.signed(0x80000000) == -(2**31)
    assert law.signed(0x1_00000001) == 1


@pytest.mark.parametrize(
    ("shape", "at_zero", "at_quarter", "at_half"),
    [(0, 0.0, 1.0, 0.0), (1, 1.0, 0.5, 0.0), (2, -1.0, -0.5, 0.0), (3, 1.0, 1.0, -1.0)],
)
def test_wave_phases(shape, at_zero, at_quarter, at_half):
    got = [law.wave(shape, p) for p in (0, 0x40000000, 0x80000000)]
    if shape in (1, 2):
        # the saws step between their ends at half a cycle
        got[2] = law.wave(shape, 0xFFFFFFFF) + (-1.0 if shape == 2 else 1.0)
    assert got == pytest.approx([at_zero, at_quarter, at_half], abs=1e-6)


def test_s_and_h_holds_the_signed_state():
    assert law.wave(4, 123, 0x80000000) == -1.0
    assert law.wave(4, 456, 0x40000000) == 0.5


def test_lcg_is_the_noise_recurrence():
    assert law.lcg(0) == 0x3619636B
    assert law.lcg(1) == (0x0BB38435 + 0x3619636B) & 0xFFFFFFFF


def test_generator_draws_once_per_cycle():
    rows = law.generator(0x10000000, 1, 64, law.SEED)
    assert [p for p, _ in rows[:2]] == [0x10000000, 0x20000000]
    changes = [i for i in range(1, 64) if rows[i][1] != rows[i - 1][1]]
    # 16 passes per cycle; the draw is where the phase passes zero, and the first pass from a
    # cleared comparison word draws once more
    assert changes == [15, 31, 47, 63]
    assert rows[0][1] == law.lcg(law.SEED)
    assert rows[15] == (0, law.lcg(law.lcg(law.SEED)))


def test_the_multiplier_scales_the_phase():
    assert [p for p, _ in law.generator(0x01000000, 32, 3, 0)] == [
        0x20000000,
        0x40000000,
        0x60000000,
    ]


def test_the_divisions_run_from_four_bars_to_a_sixty_fourth():
    assert [law.rate_bin(r) for r in (0, 7, 8, 64, 127)] == [0, 0, 1, 8, 16]
    assert law.beats(0) == 16.0
    assert law.beats(8) == 1.0
    assert law.beats(9) == pytest.approx(2.0 / 3.0)
    assert law.beats(16) == 1.0 / 16.0
    assert len(law.MULTIPLIERS) == 17


def test_as_float_reads_ieee_bits():
    assert law.as_float(0x3F800000) == 1.0

"""Checks of the unused-stage models and their golden generator; the oracle run is local only."""

from __future__ import annotations

import synth_stage_golden8 as g8
import synth_stage_golden_rare as gold
import synth_stage_rare as rare
import synth_stage_sync as sync
import synth_wave_model as m


def lane(shape: float, dt: float = 0.01) -> m.Lane:
    return g8.blank(pitch=m.f2u(2.0 * dt), phase1=0x12345678, spread=m.f2u(shape))


def samples(stage, ln: m.Lane) -> list[float]:
    out, _, _ = stage([ln, ln])
    return [float(m.ld(w)) for w in out[0]]


def test_increments_and_phases_follow_the_pitch_word():
    inc1, inc2 = rare.increments(lane(0.5))
    assert inc1 == inc2
    assert abs(inc1 / 2**31 - 0.02) < 1e-6
    assert rare.phases(0xFFFFFFFF, 2) == [1, 3, 5, 7]


def test_each_stage_advances_its_own_phase_step():
    for stage, div in (
        (rare.stage_sub1, 4),
        (rare.stage_sub2, 2),
        (rare.stage_sync0, 1),
        (rare.stage_shape_sine6, 1),
    ):
        ln = lane(0.5)
        _, phase1, _ = stage([ln, ln])
        step = m.u32(phase1[0] - ln.phase1)
        inc = rare.increments(ln)[0]
        assert abs(step - 4 * inc // div) <= 4


def test_the_knob_changes_every_stage():
    for stage in (rare.stage_sub1, rare.stage_sub2, rare.stage_sync0, rare.stage_shape_sine6):
        assert samples(stage, lane(0.0)) != samples(stage, lane(1.0))


def test_sync0_offset_is_a_quarter_at_ratio_one():
    words = sync.table()
    ln = lane(0.0)
    ln.spread = m.f2u(0.0)
    words = [m.f2u(1.0)] * len(words)
    h, k, _ = rare.sync0_setup(ln, words, rare.increments(ln)[0])
    assert (h, k) == (m.ONE, m.X(1, 4))


def test_a_level_of_zero_keeps_the_sign_of_the_mix():
    ln = lane(0.5)
    out, _, _ = rare.run([ln, ln], lambda _ln, p, inc: ([-m.ONE] * 4, p), [m.X(0), m.X(0)])
    assert out[0] == [0x80000000] * 4


def test_the_golden_file_is_one_row_per_sample():
    rows = gold.rows("SUB2")
    assert len(rows) == 6 * 5 * 8 * 2 and len(rows[0]) == 4
    # the grid covers the whole cycle and starts just under the wraps
    assert min(gold.STARTS) < 0x01000000 and max(gold.STARTS) > 0xFF000000
    assert set(gold.STAGES) == {"SUB1", "SUB2", "SYNC0", "SS6"}

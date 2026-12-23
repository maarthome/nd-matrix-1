"""Tests of tools/arm_smp_start.py: the start model and the verdict on synthetic data."""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import arm_smp_start as st  # noqa: E402

#: A kernel that passes tap 2 (sample `counter - 4`) through: Q31 one at every phase.
KERNEL = [(1 << 31) - 1 if t == 2 else 0 for t in range(st.TAPS) for _ in range(st.PHASES)]
SAMPLES = {i: (i + 5) * 1000 for i in range(-4, 400)}
GAINS = [1 << 30] * 300


def bus_of(first_counter: int, start: int = 20) -> list[int]:
    want = st.model(SAMPLES, KERNEL, 1 << 32, GAINS, start, first_counter)
    return [0] * start + [now for _, now in want] + [0] * 10


def test_the_counter_picks_the_first_position():
    assert st.interpolate(SAMPLES, KERNEL, 0, 0) == SAMPLES[-4]
    assert st.interpolate(SAMPLES, KERNEL, 4, 0) == SAMPLES[0]
    assert st.interpolate({}, KERNEL, 0, 0) == 0


def test_compare_takes_the_closer_gain_candidate():
    assert st.compare([10, 21, 30], [(9, 10), (20, 22), (30, 31)]) == (2, 1)


def test_the_best_start_separates_the_two_first_counters():
    bus = bus_of(0)
    lead = st.best_start(bus, SAMPLES, KERNEL, 1 << 32, GAINS, 0)
    control = st.best_start(bus, SAMPLES, KERNEL, 1 << 32, GAINS, 4)
    assert lead == (0, st.FRAMES_CHECKED, 20)
    assert control[0] > 0


def test_a_voice_is_cleared_only_when_the_stale_words_are_zero_at_its_start():
    stale = (0, st.STALE, st.STALE, st.STALE)
    idle, running = (0, 0, 0, 0), (1, 1, 7, 0)
    assert st.cleared_before_start([stale, idle, running])
    assert not st.cleared_before_start([stale, stale, running])
    assert not st.cleared_before_start([stale, idle, idle])
    assert not st.cleared_before_start([idle, idle, running])


def test_arm_writes_lists_only_the_start_words():
    rec = st.vr.voice_addresses(1)[0]
    messages = [(rec + st.GAIN, 1), (rec + st.COUNTER, 2), (rec + st.HIST_OFF, 3)]
    assert st.arm_writes(messages, (1,)) == [rec + st.COUNTER, rec + st.HIST_OFF]
    assert st.arm_writes(messages, (0,)) == []
    assert st.signed(0xFFFFFFFF) == -1


def test_the_verdict_needs_every_check():
    good, bad = (0, 200, 190), (900, 0, 191)
    assert st.verdict([], {0: True}, 1000, good, bad)[1]
    assert not st.verdict([5], {0: True}, 1000, good, bad)[1]
    assert not st.verdict([], {0: False}, 1000, good, bad)[1]
    assert not st.verdict([], {0: True}, 1000, bad, bad)[1]
    lines, _ = st.verdict([], {0: True}, 1000, good, bad)
    assert lines[2].startswith("first counter 0: 200/200")


def test_voice_state_reads_the_active_word_and_the_three_start_words():
    class Memory:
        def dump(self, addr, count):
            return [addr] * count

    offsets = (st.ACTIVE, st.COUNTER, st.ACCUMULATOR, st.HIST_OFF)
    assert st.voice_state(Memory(), 1000) == tuple(1000 + f for f in offsets)

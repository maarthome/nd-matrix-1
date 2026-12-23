"""Tests of the pure parts of `arm_bass_alloc_oracle`."""

from __future__ import annotations

import arm_bass_alloc_oracle as oracle


def test_fnv1a_matches_the_published_vectors() -> None:
    assert oracle.fnv1a(b"") == 0xCBF29CE484222325
    assert oracle.fnv1a(b"a") == 0xAF63DC4C8601EC8C


def test_stream_hash_covers_addresses_and_words_in_order() -> None:
    a = oracle.stream_hash([(1, 2), (3, 4)])
    assert a == oracle.fnv1a(bytes.fromhex("01000000020000000300000004000000"))
    assert a != oracle.stream_hash([(3, 4), (1, 2)])


def test_a_script_releases_only_held_keys_and_is_repeatable() -> None:
    events = oracle.script(3, 200, (24, 60))
    assert events == oracle.script(3, 200, (24, 60))
    held: set[int] = set()
    for down, key, gap in events:
        assert gap in oracle.GAPS
        if down:
            assert key not in held
            held.add(key)
        else:
            held.remove(key)
        assert len(held) <= oracle.HELD_MAX + 1


def test_the_golden_script_releases_only_held_keys() -> None:
    held: set[int] = set()
    for down, key, _gap in oracle.SCRIPT:
        held.add(key) if down else held.remove(key)
    assert not held


class _Model:
    def __init__(self, at: int) -> None:
        self.at, self.voices = at, []

    def key_on(self, _key: int, tick: int) -> None:
        if tick >= self.at:
            self.voices = [_Voice()]


class _Voice:
    owner, alloc, start, end, releasing, live = None, 0, 0, 0, False, True


def test_event_tick_reads_the_allocation_time_or_searches_the_model() -> None:
    empty = (None, 0, 0, 0, False, False)
    taken = (None, 77, 77, 80, False, True)
    assert oracle.event_tick([empty], [taken], 70, None, True, 36) == 77
    state = [(None, 0, 0, 0, False, True)]
    assert oracle.event_tick(state, state, 70, _Model(73), True, 36) == 73

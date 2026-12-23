"""Unit tests for tools/organ_bass_keys.py (window decoding; no ARM harness)."""

from __future__ import annotations

from pathlib import Path

import organ_bass_keys as bk

DATA = Path(__file__).resolve().parents[2] / "docs/research/data"


def test_window_of_maps_addresses_to_windows() -> None:
    assert bk.window_of(0x951F1) == (1, 0)
    assert bk.window_of(0x95265) == (2, 36)
    assert bk.window_of(0x95116) is None and bk.window_of(0x95285) is None


def test_weight_rows_and_first_values_keep_the_first_write() -> None:
    rows = bk.weight_rows(36, [(0x951F1, 5), (0x95116, 7), (0x951F1, 6), (0x9524D, 9)])
    assert rows == [(36, 1, 0, 5), (36, 1, 0, 6), (36, 2, 12, 9)]
    assert bk.first_values(rows, 1) == {36: {0: 5}}
    assert bk.first_values(rows, 2) == {36: {12: 9}}


def test_positions_drop_the_values() -> None:
    assert bk.positions([(36, 1, 0, 5), (36, 2, 12, 9)]) == [(36, 1, 0), (36, 2, 12)]


def test_the_committed_bass_key_table_holds_positions_only() -> None:
    lines = (DATA / "bass-keydown.csv").read_text().splitlines()
    assert lines[0] == "key,window,index"
    assert all(len(line.split(",")) == 3 and "x" not in line for line in lines[1:])

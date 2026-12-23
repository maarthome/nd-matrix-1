"""Tests of the pure helpers of `tools/arm_clav_rockers.py` (no firmware)."""

import json
from pathlib import Path

import arm_clav_rockers as cr
import pytest

DATA = Path(__file__).resolve().parents[2] / "docs/research/data/clav-rocker-leds.json"
A, B, C = ("10", 6, 7), ("10", 5, 7), ("10", 6, 6)


def buffers(*clear: tuple[str, int]) -> dict[str, bytes]:
    out = {n: bytearray(b"\xff" * (cr.COLUMNS * w)) for n, _, w in cr.LED_BUFFERS}
    for name, bit in clear:
        out[name][bit // 8] &= ~(1 << bit % 8) & 0xFF
    return {n: bytes(b) for n, b in out.items()}


def test_lit_leds_are_the_clear_bits_by_column() -> None:
    assert cr.lit_leds(buffers()) == set()
    lit = cr.lit_leds(buffers(("10", 6 * 32 + 7), ("14", 3 * 8 + 1)))
    assert lit == {("10", 6, 7), ("14", 3, 1)}


def test_changing_drops_the_leds_on_in_every_frame() -> None:
    other = ("24", 0, 0)
    assert cr.changing([{other}, {other, A}]) == [set(), {A}]


def test_acoustic_values_name_the_three_leds() -> None:
    leds = cr.timbre_leds({0: set(), 1: {A}, 2: {B}, 3: {C}})
    assert leds == [A, B, C]
    assert cr.rockers_of({C, A}, leds) == ["soft", "brilliant"]
    with pytest.raises(ValueError, match="outside"):
        cr.rockers_of({("24", 0, 0)}, leds)
    with pytest.raises(ValueError, match="share"):
        cr.timbre_leds({0: set(), 1: {A}, 2: {A}, 3: {C}})
    with pytest.raises(ValueError, match="one LED"):
        cr.timbre_leds({0: set(), 1: {A, B}, 2: {B}, 3: {C}})


def test_report_lists_every_clav_value() -> None:
    acoustic = {0: set(), 1: {A}, 2: {B}, 3: {C}}
    clav = {v: {led for i, led in enumerate((A, B, C)) if v >> i & 1} for v in range(8)}
    data = cr.report(acoustic, clav, {1: ["x"]})
    assert [r["keq"] for r in data["clav"]] == list(range(8))
    assert data["clav"][5] == {"keq": 5, "rockers": ["soft", "brilliant"], "oled": []}


def test_committed_run_is_the_binary_count_of_the_rockers() -> None:
    rows = json.loads(DATA.read_text(encoding="utf-8"))["clav"]
    for row in rows:
        assert row["rockers"] == [n for i, n in enumerate(cr.ROCKERS) if row["keq"] >> i & 1]
    assert len(rows) == 8

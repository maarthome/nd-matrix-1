"""Tests of `tools/fx2_rate_fraction.py` on synthetic words (no firmware)."""

from __future__ import annotations

import fx2_rate_fraction as fr


def test_cell_is_q16_and_the_far_value_is_far() -> None:
    assert fr.cell(40.25) == 40 * 65536 + 16384
    assert fr.cell(127) == 127 << 16
    assert (fr.far_from(40.25), fr.far_from(64.75), fr.far_from(100)) == (127, 0, 0)


def test_rounding_tells_nearest_from_interpolation() -> None:
    def stepped(value: float) -> dict:
        return {"a": int(value + 0.5)}

    def linear(value: float) -> dict:
        return {"a": int(value * 4)}

    assert [fr.rounding(stepped, x) for x in fr.RATES] == ["floor", "ceil", "ceil"]
    assert [fr.rounding(linear, x) for x in fr.RATES] == ["continuous"] * 3


def test_nearest_is_half_up() -> None:
    assert [fr.nearest(x) for x in (3.25, 3.5, 3.75)] == ["floor", "ceil", "ceil"]


def test_format_row_flags_a_type_that_does_not_round_to_nearest() -> None:
    good = fr.format_row(4, ["floor", "ceil", "ceil"])
    assert good.startswith("type  4") and good.endswith("nearest")
    assert fr.format_row(0, ["continuous"] * 3).endswith("OTHER")

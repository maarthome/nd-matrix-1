"""Unit tests for tools/arm_octave_limit.py (the pure model; the ARM check needs the firmware)."""

from __future__ import annotations

import arm_octave_limit as ol
import pytest


def test_digest_is_pinned_for_the_rust_port() -> None:
    # `engine/zone_octave.rs` pins the same value.
    assert ol.digest() == 0x2D941720E3F865DB


def test_the_limits_follow_the_zone_keys() -> None:
    assert ol.limits(21, 108) == (-1, 1)  # no split
    assert ol.limits(21, 59) == (-1, 5)  # below a middle split
    assert ol.limits(60, 108) == (-4, 1)  # above it
    assert ol.limits(21, 108, widen=1) == (-2, 2)  # section class 2


def test_clamp_keeps_values_inside_the_limits() -> None:
    assert [ol.clamp(v, 21, 108) for v in (-6, -1, 0, 1, 6)] == [-1, -1, 0, 1, 1]
    assert ol.clamp(2, 21, 59) == 2


def test_zone_limits_read_the_zone_table() -> None:
    mid = (False, True, False)
    assert ol.zone_limits(0, mid, (1, 4, 7)) == (-1, 5)
    assert ol.zone_limits(6, mid, (1, 4, 7)) == (-4, 1)


def test_check_without_images_is_an_argument_error(capsys: pytest.CaptureFixture[str]) -> None:
    with pytest.raises(SystemExit) as e:
        ol.main(["--check"])
    assert e.value.code == 2
    assert "--check" in capsys.readouterr().err

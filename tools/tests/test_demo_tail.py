"""Tests for tools/demo_tail.py on synthetic decays (no audio files, no ffmpeg)."""

from __future__ import annotations

import sys
from pathlib import Path

import numpy as np
import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import demo_tail as dt  # noqa: E402

R = 8000


def noise(seconds: float) -> np.ndarray:
    return np.random.default_rng(1).standard_normal((int(seconds * R), 2))


def test_held_reports_the_decay_of_each_half_second() -> None:
    t = np.arange(4 * R) / R
    x = noise(4.0) * (10 ** (-6.0 * t / 20))[:, None]  # 6 dB/s, so 3 dB per window
    got = dt.held(x, 0.0, 20, rate=R)
    assert len(got) == 8  # the windows past the end are left out
    assert np.allclose(np.diff(got), -3.0, atol=0.4)


def test_tail_finds_the_release_step_and_its_t60() -> None:
    t = np.arange(4 * R) / R
    gain_db = np.where(t < 2.0, 0.0, -15.0 - 30.0 * (t - 2.0))  # 30 dB/s is a T60 of 2 s
    env = dt.envelope(noise(4.0) * (10 ** (gain_db / 20))[:, None], rate=R)
    r = dt.tail(env, 1.0, 3.0)
    assert r["t60_s"] == pytest.approx(2.0, rel=0.05)
    assert r["start_s"] == pytest.approx(2.0, abs=0.25)
    assert r["step_db"] > 15
    assert r["residual_db"] < 1.0


def test_tail_rejects_a_flat_signal() -> None:
    env = dt.envelope(noise(3.0), rate=R)
    with pytest.raises(ValueError):
        dt.tail(env, 3.0, 3.0)
    with pytest.raises(ValueError):
        dt.tail(np.zeros(60), 0.5, 1.0)


def test_main_prints_numbers_only(monkeypatch, capsys) -> None:
    monkeypatch.setattr(dt, "load", lambda path: np.ones((3 * dt.RATE, 2)))
    assert dt.main(["held", "x.wav", "0", "--count", "3"]) == 0
    assert capsys.readouterr().out.split() == ["0", "0", "0"]

"""Tests of the verified-words unison golden generator (no firmware needed)."""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import synth_stage_golden11 as g  # noqa: E402
import synth_wave_model as m  # noqa: E402


def test_words_come_from_the_committed_capture() -> None:
    w = g.load_words()
    assert len(w) == 74
    t = g.type_of(6, 0)
    assert t == 22
    assert abs(float(m.ld(w[t][16])) - 0.0883883461) < 1e-9
    assert abs(float(m.ld(w[t][-32])) - 0.997116029) < 1e-9


def test_rows_cover_every_case_with_finite_outputs() -> None:
    rows = g.rows()
    assert len(rows) == len(g.CASES) * len(g.PITCHES) * len(g.SPREADS)
    for n, _, _, out in rows:
        assert len(out) == 8
        # Unison 0 puts one signal on both lanes; the Unison rows split them
        assert (out[:4] == out[4:]) == (g.CASES[n][4] == 0)
        assert all(abs(float(m.ld(w & 0xFFFFFFFF))) < 4.0 for w in out)
    assert rows == g.rows(), "deterministic"


def test_rust_text_declares_the_tables() -> None:
    text = g.rust()
    for name in ("CASE", "DT", "S5", "OUT", "OUT_Y"):
        assert f"pub(super) const {name}:" in text
    assert "golden_tables_have_the_documented_shape" in text


def test_unison_rows_replace_the_base_lane_weights() -> None:
    t = g.type_of(5, 0)
    base, under = g.load_words()[t], g.load_words(2)[t]
    # lane y takes lane x through its cross weight at Unison 0, its own voices under Unison
    assert float(m.ld(base[-15])) == 0.0 and float(m.ld(base[-14])) == 1.0
    assert float(m.ld(under[-15])) == float(m.ld(under[-16])) > 0.8

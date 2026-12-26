"""Variant list of `tools/synth_filter_variants.py` (no firmware, no renders)."""

import lle_census_variants as cv
import synth_filter_variants as s


def test_every_variant_builds_on_the_d1595_switches_and_is_a_synth_switch():
    for name, flags in s.VARIANTS.items():
        assert flags[: len(s.D1595)] == s.D1595
        assert cv.engines_of(name) == {"synth", "sample"}


def test_main_registers_the_variants_and_selects_only_them(monkeypatch):
    seen = {}
    monkeypatch.setattr(cv, "SWITCHES", {})
    monkeypatch.setattr(cv, "main", lambda argv: seen.setdefault("argv", argv) and 0)
    assert s.main(["--work", "W"]) == 0
    assert seen["argv"].count("--only") == len(s.VARIANTS)
    assert set(cv.SWITCHES) == set(s.VARIANTS)

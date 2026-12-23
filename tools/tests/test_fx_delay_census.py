"""Tests of tools/fx_delay_census.py (synthetic decoded programs)."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import fx_delay_census as dc  # noqa: E402


def block(on: bool, mode: int = 0, morph: float = 0.0) -> dict:
    return {"delay_enabled": on, "delay_mode": mode, "delay_rate_morph": {"wheel": morph}}


def test_census_counts_enabled_sections_modes_and_digital_morphs():
    programs = [
        {"piano": {"enabled": True, "fx_a": block(True, 2), "fx_b": block(True, 1, 0.5)}},
        {"synth": {"enabled": True, "fx_a": block(True, 3, 0.5)}},
        {"piano": {"enabled": False, "fx_a": block(True)}, "synth": {"fx_a": block(False)}},
        {"organ": {"fx": block(True)}},
    ]
    got = dc.census(programs, ("piano", "synth"))
    assert got == {"on": 2, "analog": 2, "digital": 1, "digital_time_morph": 1}
    assert dc.census(programs, ("organ",))["on"] == 1

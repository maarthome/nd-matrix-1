"""Tests of tools/fx_delay_census.py (synthetic decoded programs)."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import fx_delay_census as dc  # noqa: E402


def block(on: bool, mode: int = 0, morph: float = 0.0) -> dict:
    return {"delay_enabled": on, "delay_mode": mode, "delay_rate_morph": {"wheel": morph}}


def test_only_the_blocks_of_layers_that_are_on_count():
    piano = {"layer_a": {"enabled": False}, "layer_b": {"enabled": True}}
    piano |= {"fx_a": block(True), "fx_b": block(True, 2)}
    assert [b["delay_mode"] for b in dc.delays({"piano": piano}, ("piano",))] == [2]
    organ = {"layer_a_enabled": False, "layer_b_enabled": False, "fx": block(True)}
    assert dc.delays({"organ": organ}, ("organ",)) == []
    organ["layer_b_enabled"] = True
    assert len(dc.delays({"organ": organ}, ("organ",))) == 1


def test_census_counts_modes_and_digital_morphs():
    on = {"enabled": True}
    programs = [
        {
            "piano": {
                "layer_a": on,
                "layer_b": on,
                "fx_a": block(True, 2),
                "fx_b": block(True, 1, 0.5),
            }
        },
        {"synth": {"layer_a": on, "fx_a": block(True, 3, 0.5)}},
        {"piano": {"layer_a": on, "fx_a": block(False)}},
        {"organ": {"layer_a_enabled": True, "fx": block(True)}},
    ]
    got = dc.census(programs, ("piano", "synth"))
    assert got == {"on": 2, "analog": 2, "digital": 1, "digital_time_morph": 1}
    assert dc.census(programs, ("organ",))["on"] == 1

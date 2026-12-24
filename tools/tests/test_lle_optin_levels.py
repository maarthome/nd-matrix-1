import argparse
from pathlib import Path

import lle_optin_levels as optin
import pytest


def row(**kw):
    base = {"engines": ["piano"], "piano_layer": "A", "piano_one_of_two": False}
    return base | kw


def test_only_a_lone_piano_layer_a_is_read_from_the_bus_tap():
    assert optin.single_piano_a(row())
    assert not optin.single_piano_a(row(engines=["piano", "organ"]))
    assert not optin.single_piano_a(row(piano_layer="B"))
    assert not optin.single_piano_a(row(piano_one_of_two=True))


def test_summary_counts_the_rows_within_1db_and_takes_colour_where_there_is_one():
    rows = [
        {"program": "x", "a": {"level": -3.0, "colour": 2.0}},
        {"program": "y", "a": {"level": 0.5, "colour": 4.0}},
    ]
    got = optin.summarize(rows, ["a", "missing"])
    assert got["a"]["n"] == 2
    assert got["a"]["mean_abs"] == 1.75
    assert got["a"]["within_1db"] == 1
    assert got["a"]["colour_median"] == 3.0
    assert "missing" not in got
    assert "colour_median" not in optin.summarize([{"a": {"level": 1.0}}], ["a"])["a"]


def test_the_organ_sweep_renders_organ_only_copies_with_the_set_flags():
    a = argparse.Namespace(
        kind="organ", bin=Path("b"), backup=Path("k"), work=Path("w"), jobs=2, entries=None
    )
    cmd = optin.native_command(a, "chain", optin.ORGAN_SETS["chain"])
    assert "--organ-only" in cmd
    assert cmd[-2:] == ["--organ-level", "chain"]
    a.kind = "piano"
    assert "--organ-only" not in optin.native_command(a, "fx1", optin.PIANO_SETS["fx1"])


def test_a_failed_oracle_run_is_not_counted_as_silent(tmp_path, monkeypatch):
    monkeypatch.setattr(optin.census, "run_oracle", lambda *_: {"rc": 1})
    a = argparse.Namespace(work=tmp_path, lle_dir=tmp_path, bin=tmp_path)
    assert optin.organ_reference(a, {"slug": "x"}) is optin.FAILED
    # a run that reports success and writes no WAV is a failure too
    monkeypatch.setattr(optin.census, "run_oracle", lambda *_: {"rc": 0})
    assert optin.organ_reference(a, {"slug": "x"}) is optin.FAILED
    refs = {"f": optin.FAILED, "s": {"level": -200.0}, "n": None, "m": {"level": -20.0}}
    assert optin.split_refs(refs) == (["m"], ["s", "n"], ["f"])


def test_oracle_renders_are_reused_only_for_the_same_runner_and_images(tmp_path):
    (tmp_path / "default").mkdir()
    (tmp_path / "FX").mkdir()
    image = tmp_path / "FX" / "core1_sram.bin"
    image.write_bytes(b"a")
    (tmp_path / "lle_engine_run").write_bytes(b"runner")
    a = argparse.Namespace(work=tmp_path, lle_dir=tmp_path, bin=tmp_path)
    optin.claim_oracle(a)
    optin.claim_oracle(a)
    image.write_bytes(b"b")
    with pytest.raises(SystemExit, match="another oracle"):
        optin.claim_oracle(a)

"""Tests of the tier flags the oracle tools use."""

import lle_parity_census as parity
import lle_tiers


def test_default_is_the_uop_tier():
    assert lle_tiers.flags({}) == ["--sharc-tier", "uop"]
    assert lle_tiers.flags({lle_tiers.ENV: ""}) == ["--sharc-tier", "uop"]


def test_the_environment_selects_the_interpreter():
    assert lle_tiers.flags({lle_tiers.ENV: "interp"}) == ["--sharc-tier", "interp"]


def test_golden_commands_carry_the_tier(monkeypatch, tmp_path):
    monkeypatch.delenv(lle_tiers.ENV, raising=False)
    cmd = parity.golden_command("lle_golden", tmp_path, "pno-key", 10, tmp_path / "wav_x")
    assert cmd[-2:] == ["--sharc-tier", "uop"]

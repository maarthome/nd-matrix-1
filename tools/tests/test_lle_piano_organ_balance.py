import math

import lle_piano_organ_balance as bal
import pytest


def test_the_tap_gain_is_the_two_bus_words_master_and_dac():
    assert bal.piano_tap_to_dac_db() == pytest.approx(20 * math.log10(2.85 * 0.3732), abs=1e-6)


def test_balance_error_is_native_minus_lle_of_organ_minus_piano():
    organ = [{"lle": -20.0, "default": -10.0, "chain": -21.0}]
    piano = [{"lle": -30.0, "default": -12.0, "chain": -38.0, "chain_fx1": -31.0}]
    out = bal.balance_errors(organ, piano)
    # LLE organ is +10 dB over the piano; native default +2, chain +17, chain + FX1 +10
    assert out["default+default"]["mean"] == pytest.approx(-8.0)
    assert out["chain+chain"]["mean"] == pytest.approx(7.0)
    assert out["chain+chain_fx1"]["mean_abs"] == pytest.approx(0.0)


def test_silent_rows_are_left_out():
    rows = [{"lle": None, "default": -1.0}, {"lle": -3.0, "default": -1.0}]
    assert bal.level_errors(rows, ("default",))["default"] == {"n": 1, "mean": 2.0, "sd": 0.0}
    assert bal.balance_errors([{"lle": None, "default": 0.0, "chain": 0.0}], []) == {}


def test_the_piano_entry_is_read_from_the_render_log():
    log = 'Sounds: ProgramSoundRefs { piano_a: Some("Piano/Grand/X 6.1.npno"), piano_b: None }'
    assert bal.piano_entry(log) == "Piano/Grand/X 6.1.npno"
    with pytest.raises(ValueError):
        bal.piano_entry("Sounds: ProgramSoundRefs { piano_a: None }")


def test_fresh_dir_drops_what_an_earlier_run_left(tmp_path):
    d = tmp_path / "program"
    (d / "wav100").mkdir(parents=True)
    (d / "wav100" / "old.wav").write_bytes(b"x")
    assert bal.fresh_dir(d) == d
    assert list(d.iterdir()) == []

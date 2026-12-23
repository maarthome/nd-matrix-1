"""`synth_velocity_apply`: the pure parts (no firmware needed)."""

import gzip

import arm_dsp_capture as cap
import ns4_synth_fields as nf
import numpy as np
import synth_velocity_apply as sva


def test_the_velocity_byte_is_byte_one_of_the_key_word():
    assert sva.with_velocity(0x0B00E221, 10) == 0x0B008A21
    assert sva.with_velocity(0x0B00E200, 127) == 0x0B00FF00
    assert sva.effective_g(126) == 126
    assert sva.effective_g(127) == 128


def test_poke_scripts_are_one_line_per_word():
    assert sva.poke_script([(0xE0035, 1), (0xE01A9, 2)]) == (
        "1 0xe0035 0x00000001\n1 0xe01a9 0x00000002\n"
    )
    assert sva.poke_script([(0xC1DCC, 3)], 300) == "300 0xc1dcc 0x00000003\n"
    assert sva.w2f(sva.f2w(0.5)) == 0.5


def test_a_patch_changes_only_the_named_bit():
    raw = bytes(nf.NS4P_SYNTH_OFFSET + nf.SYNTH_PAYLOAD_LEN)
    out = sva.patch_sound_bit(raw, "osc_env_velocity", 1)
    fields = nf.read_layer_fields(nf.synth_payload_from_ns4p(out), 0)
    assert fields["osc_env_velocity"] == 1
    assert fields["osc_env_to_pitch"] == 0
    assert sum(bin(b).count("1") for b in out) == 1
    assert sva.patch_sound_bit(out, "osc_env_velocity", 0) == raw


def test_the_patch_command_writes_the_copy(tmp_path):
    src, dst = tmp_path / "a.ns4p", tmp_path / "b.ns4p"
    src.write_bytes(bytes(nf.NS4P_SYNTH_OFFSET + nf.SYNTH_PAYLOAD_LEN))
    assert sva.main(["patch", str(src), str(dst), "filter_velocity", "1"]) == 0
    assert nf.read_layer_fields(nf.synth_payload_from_ns4p(dst.read_bytes()), 0)["filter_velocity"]


def test_recall_keeps_the_last_org_core2_word_and_the_key_word(tmp_path):
    rows = [
        ("load", 1, "ORG", 0, 2, 0xE02F4, 1, 0),
        ("idle", 2, "ORG", 0, 2, 0xE02F4, 2, 0),
        ("load", 3, "PNO", 0, 2, 0xE02F4, 9, 0),
        ("k60", 4, "PNO", 0, 2, sva.KEY_WORD, 0x0B00E221, 0),
    ]
    path = tmp_path / "c.txt.gz"
    with gzip.open(path, "wt") as fh:
        for r in rows:
            phase, tick, chip, path_, core, dm, w2, pc = r
            fh.write(f"{phase} {tick} {chip} {path_} {core} {dm:x} {w2:x} {pc:x}\n")
    got = list(cap.read_rows(path))
    assert [r["dm"] for r in got] == [0xE02F4, 0xE02F4, 0xE02F4, sva.KEY_WORD]
    _, words, key = sva.recall(str(path))
    assert words == {0xE02F4: 2}
    assert key == 0x0B00E221


def test_the_gain_error_ignores_silent_samples():
    ref = np.array([1.0, -0.5, 1e-9])
    assert sva.gain_error(ref * 2.0, ref, 2.0) == 0.0
    out = ref * 2.0
    out[1] *= 1.01
    assert abs(sva.gain_error(out, ref, 2.0) - 0.01) < 1e-9


def test_two_captures_get_their_own_script_directory():
    a = sva.run_dir("w", "x/Bank_D__Pluck.txt.gz")
    b = sva.run_dir("w", "x/Bank_D__Pluck_NoVel.txt.gz")
    assert a != b
    assert a.name.startswith("Bank_D__Pluck-")
    # the same file name in another directory has its own directory too
    assert sva.run_dir("w", "y/Bank_D__Pluck.txt.gz") != a


def test_peak_error_covers_the_samples_the_relative_figure_skips() -> None:
    ref = np.array([0.0, 1e-6, 1.0])
    out = np.array([0.25, 2e-6, 2.0])
    assert sva.gain_error(out, ref, 2.0) == 0.0
    assert abs(sva.peak_error(out, ref, 2.0) - 0.125) < 1e-12

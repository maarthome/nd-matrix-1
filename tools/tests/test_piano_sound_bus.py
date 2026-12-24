"""Tests of `tools/piano_sound_bus.py` on synthetic captures."""

import argparse
import json
import sys
import zipfile
from pathlib import Path

import numpy as np
import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import piano_sound_bus as psb  # noqa: E402

RATE = psb.smp_bus_levels.FRAME_RATE


def capture(x: np.ndarray) -> bytes:
    return np.repeat(x.astype("<f4"), 2).tobytes()


def noise(frames: int = 13_000) -> np.ndarray:
    return np.random.default_rng(7).standard_normal(frames) * 0.1


def test_fit_recovers_the_delay_and_the_gain():
    x = noise()
    late = np.concatenate([np.zeros(60), 0.5 * x])
    got = psb.fit(capture(late), capture(x))
    assert got["lag"] == 60
    for gain, correlation in got["windows"]:
        assert gain == pytest.approx(-6.0206, abs=1e-3)
        assert correlation == pytest.approx(1.0, abs=1e-6)


def test_a_silent_or_short_window_has_no_figure():
    x = noise(int(0.02 * RATE))
    got = psb.fit(capture(x), capture(x))
    assert got["windows"][0][0] == pytest.approx(0.0)
    assert got["windows"][1:] == [(None, None), (None, None)]
    quiet = psb.fit(capture(np.zeros(13_000)), capture(noise()))
    assert quiet["windows"] == [(None, None)] * 3


def test_sounds_reads_the_class_byte_of_each_piano(tmp_path):
    path = tmp_path / "b.ns4b"
    body = bytearray(0x50)
    body[psb.CLASS_BYTE] = 7
    with zipfile.ZipFile(path, "w") as z:
        z.writestr("Piano/Clavinet/H.npno", bytes(body))
        z.writestr("Sample/x.nsmp4", b"")
    assert psb.sounds(path) == [("Piano/Clavinet/H.npno", 7)]


@pytest.mark.parametrize("member", ["Piano/...npno", "Piano/x/...npno"])
def test_a_member_name_that_leaves_the_output_folder_is_refused(tmp_path, member):
    path = tmp_path / "b.ns4b"
    with zipfile.ZipFile(path, "w") as z:
        z.writestr(member, bytes(0x50))
    with pytest.raises(ValueError, match="unsafe"):
        psb.sounds(path)
    assert psb.work_name("Piano/Grand/A B.npno") == "A_B"


def test_two_members_that_would_share_a_work_folder_are_refused(tmp_path):
    path = tmp_path / "b.ns4b"
    with zipfile.ZipFile(path, "w") as z:
        z.writestr("Piano/Grand/Foo Bar.npno", bytes(0x50))
        z.writestr("Piano/Upright/Foo_Bar.npno", bytes(0x50))
    with pytest.raises(ValueError, match="share"):
        psb.sounds(path)


def test_census_counts_programs_by_the_class_on_an_enabled_layer(tmp_path, monkeypatch, capsys):
    path = tmp_path / "b.ns4b"
    with zipfile.ZipFile(path, "w") as z:
        for name, cls in (("Grand", 5), ("Harpsi", 7), ("Clav", 4)):
            body = bytearray(0x50)
            body[psb.CLASS_BYTE] = cls
            z.writestr(f"Piano/{name}.npno", bytes(body))
    bank = tmp_path / "programs" / "Bank A"
    bank.mkdir(parents=True)
    plans = {"g": ("Grand", None), "h": ("Clav", "Harpsi"), "n": (None, None)}
    for stem, (a, b) in plans.items():
        (bank / f"{stem}.ns4p").write_text(f"{a or ''},{b or ''}")

    def layers(program):
        return {
            key: {"enabled": bool(n), "name_hash": psb.pb.nord_name_hash(n) if n else 0}
            for key, n in zip(("layer_a", "layer_b"), program.decode().split(","), strict=True)
        }

    monkeypatch.setattr(psb.pb, "program_piano_layers", layers)
    assert psb.main(["--ns4b", str(path), "--census", str(bank.parent)]) == 0
    assert json.loads(capsys.readouterr().out) == {
        "programs": 3,
        "with_piano": 2,
        "two_voice": 1,
        "harpsichord": ["Bank A/h"],
    }


def test_the_sweep_needs_its_inputs(tmp_path):
    with pytest.raises(SystemExit):
        psb.main(["--ns4b", str(tmp_path / "b")])


def test_lle_key_follows_the_program_and_the_images(tmp_path):
    names = ["live", "smp", "eeprom", "ns4b", "bank0_CODE.bin", "bank0_SRAM.bin"]
    for name in names:
        (tmp_path / name).write_bytes(name.encode())
    args = argparse.Namespace(
        note=60,
        fw_dir=tmp_path,
        **{n: tmp_path / n for n in ("live", "smp", "eeprom", "ns4b")},
    )
    key = psb.lle_key(args, b"p")
    assert psb.lle_key(args, b"p") == key
    assert psb.lle_key(args, b"q") != key
    (tmp_path / "smp").write_bytes(b"other image")
    assert psb.lle_key(args, b"p") != key


def test_summary_groups_by_class_and_lists_failures():
    rows = [
        {"sound": "a", "class": 5, "lag": 0, "windows": [(-8.0, 1.0), (-8.0, 1.0), (None, None)]},
        {"sound": "b", "class": 5, "lag": 0, "windows": [(-6.0, 1.0), (-6.0, 1.0), (None, None)]},
        {"sound": "c", "class": 7, "error": "no voice"},
    ]
    text = "\n".join(psb.summary(rows))
    assert "class  5 n= 2: -7.00 (-8.00..-6.00) | -7.00 (-8.00..-6.00) | --" in text
    assert "FAILED c: no voice" in text
    assert "class  7 n=" not in text

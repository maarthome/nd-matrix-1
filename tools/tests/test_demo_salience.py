import json
import wave

import demo_salience as dn
import numpy as np


def tone(midi: int, seconds: float) -> np.ndarray:
    t = np.arange(round(seconds * dn.RATE)) / dn.RATE
    f0 = 440 * 2 ** ((midi - 69) / 12)
    return sum(np.sin(2 * np.pi * f0 * h * t) / h for h in range(1, 6)) * 0.2


def test_estimate_finds_two_notes_in_turn():
    x = np.concatenate([tone(57, 0.8), tone(64, 0.8)])
    notes = dn.estimate(x)
    assert [n["midi"] for n in notes][:2] == [57, 64]
    assert abs(notes[1]["onset_s"] - 0.8) < 0.1


def test_similarity_is_high_for_the_same_notes_and_low_otherwise():
    x = np.concatenate([tone(57, 1.0), tone(64, 1.0)])
    y = np.concatenate([tone(50, 1.0), tone(71, 1.0)])
    assert dn.similarity(x, x) > 0.99
    assert dn.similarity(x, x, shift=0.5) < 0.5
    assert dn.similarity(x, y) < 0.5


def test_main_writes_an_events_file_for_the_window(tmp_path):
    wav, out = tmp_path / "a.wav", tmp_path / "n.json"
    x = np.concatenate([np.zeros(dn.RATE // 2), tone(60, 1.0)])
    with wave.open(str(wav), "wb") as w:
        w.setparams((1, 2, dn.RATE, 0, "NONE", ""))
        w.writeframes((x * 32767).astype("<i2").tobytes())
    dn.main([str(wav), "0.5", "1.5", str(out)])
    events = json.loads(out.read_text(encoding="utf-8"))["events"]
    assert events[0]["midi"] == 60 and events[0]["onset_s"] == 0.0

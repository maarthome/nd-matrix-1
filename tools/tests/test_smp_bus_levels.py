import math
import struct
import wave

import pytest
import smp_bus_levels as b

R = b.FRAME_RATE


def pack(x: list[float]) -> bytes:
    return b"".join(struct.pack("<ff", v, v) for v in x)


def tone(n: int, amp: float, start: int = 0, total: int | None = None) -> list[float]:
    total = total or n + start
    return [
        amp * math.sin(2 * math.pi * 261.6 * (i - start) / R) if start <= i < start + n else 0.0
        for i in range(total)
    ]


def test_mono_mixes_and_drops_nonfinite():
    d = struct.pack("<ffff", 1.0, 0.0, float("nan"), 0.5)
    assert b.mono(d) == [0.5, 0.25]
    assert b.mono(b"") == []


def test_silent_file_has_no_onset():
    lv = b.bus_levels(pack([0.0] * 5000))
    assert lv["onset_s"] is None and lv["held_rms_db"] is None and lv["peak_db"] is None


def test_held_window_of_a_tone_with_a_delay():
    start = int(0.05 * R)
    lv = b.bus_levels(pack(tone(int(0.5 * R), 0.1, start)))
    assert abs(lv["onset_s"] - 0.05) < 0.004
    assert abs(lv["held_peak_db"] - b.db(0.1)) < 0.2
    assert abs(lv["held_rms_db"] - (b.db(0.1) - 3.01)) < 0.3


def test_short_file_has_no_held_window():
    lv = b.bus_levels(pack(tone(int(0.05 * R), 0.1)))
    assert lv["onset_s"] is not None and lv["held_rms_db"] is None


def test_layer_bus_addresses():
    assert b.LAYER_BUS == {"A": 0x9404E, "B": 0x9405A}


def test_a_capture_that_ends_inside_the_window_has_no_held_level():
    lv = b.bus_levels(pack(tone(int(0.15 * R), 0.1)))  # 0.15 s: window ends at 0.2375 s
    assert lv["onset_s"] is not None and lv["held_rms_db"] is None and lv["held_peak_db"] is None
    full = b.bus_levels(pack(tone(int(0.3 * R), 0.1)))
    assert full["held_rms_db"] is not None


def test_a_stereo_wav_becomes_the_bus_words(tmp_path):
    path = tmp_path / "a.wav"
    with wave.open(str(path), "wb") as w:
        w.setnchannels(2)
        w.setsampwidth(2)
        w.setframerate(48_000)
        w.writeframes(struct.pack("<4h", 16384, -16384, 8192, 8192))
    data, rate = b.wav_bus_bytes(path)
    assert rate == 48_000
    assert b.mono(data) == [0.0, 0.25]


def test_only_programs_that_bind_a_sounding_layer_a_are_measured():
    on = {"gain": 1.0, "level": 1.0}
    expect = [
        {"entry": "a", "layers": {"piano_a": on}},
        {"entry": "silent", "layers": {"piano_a": {"gain": 0.0, "level": 1.0}}},
        {"entry": "b", "layers": {"piano_b": on}},
        {"entry": "mixed", "layers": {"piano_a": on, "synth_a": on}},
    ]
    assert b.layer_a_programs(expect) == ["a", "mixed"]
    assert b.piano_only(expect[0])
    assert not b.piano_only(expect[3])


def test_gap_stats_compare_the_bus_in_dac_terms_with_the_native_level():
    def rec(bus, native):
        return {"bus": {"held_rms_db": bus}, "native": {"held_rms_db": native}}

    stats = b.gap_stats(
        [rec(-30.0, -23.98), rec(-20.0, -13.98), rec(-10.0, -2.98), rec(None, -1.0)]
    )
    assert stats["n"] == 3
    assert round(stats["median_db"], 2) == 0.0
    assert stats["corr"] > 0.99
    assert b.gap_stats([rec(-30.0, -20.0)])["sd_db"] is None


def test_a_float_wav_is_read_as_written(tmp_path):
    words = struct.pack("<4f", 0.5, -0.5, 0.25, 0.25)
    fmt = struct.pack("<HHIIHH", 3, 2, 48_000, 384_000, 8, 32)
    chunks = b"fmt " + struct.pack("<I", len(fmt)) + fmt
    chunks += b"data" + struct.pack("<I", len(words)) + words
    path = tmp_path / "f.wav"
    path.write_bytes(b"RIFF" + struct.pack("<I", 4 + len(chunks)) + b"WAVE" + chunks)
    assert b.wav_bus_bytes(path) == (words, 48_000)
    path.write_bytes(b"nope")
    with pytest.raises(ValueError):
        b.wav_bus_bytes(path)

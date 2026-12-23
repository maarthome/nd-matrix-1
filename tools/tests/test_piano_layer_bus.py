"""`piano_layer_bus`: the solo copies, the per layer record and the layer B against A summary."""

import argparse
import struct
import zlib
from pathlib import Path

import piano_layer_bus as plb


def program() -> bytes:
    """A blank `.ns4p` sized file with both piano layers enabled."""
    data = bytearray(plb.pb.CBIN_HEADER + plb.pb.PIANO_BLOCK[1])
    for bit in plb.pb.ENABLE_BIT.values():
        data[plb.pb.CBIN_HEADER + plb.pb.PIANO_BLOCK[0] + bit // 8] |= 0x80 >> bit % 8
    return bytes(data)


def enabled(data: bytes) -> list[bool]:
    return [v["enabled"] for v in plb.pb.program_piano_layers(data).values()]


def test_solo_switches_only_the_other_layer_off_and_refreshes_the_checksum():
    both = program()
    assert plb.two_layers(both)
    for layer, want in (("a", [True, False]), ("b", [False, True])):
        out = plb.solo(both, layer)
        assert enabled(out) == want and not plb.two_layers(out)
        assert len(out) == len(both)
        assert struct.unpack_from("<I", out, 0x18)[0] == zlib.crc32(out[0x2C:])


def test_commands_name_the_layer_bus_and_the_native_layer():
    args = argparse.Namespace(
        fw_dir=Path("fw"), eeprom=Path("e"), live=Path("l"), ns4b=Path("b"), smp=Path("s"),
        native=Path("n"),
    )  # fmt: skip
    for layer, bus in (("a", "0x9404e"), ("b", "0x9405a")):
        cmd = plb.lle_command(args, Path("p"), layer, Path("w"))
        assert cmd[cmd.index("--bus-tap") + 1] == bus
        assert plb.native_command(args, Path("p"), layer, Path("o")) == ["n", "b", "p", layer, "o"]


def test_record_gap_needs_both_levels():
    level = {"held_rms_db": -20.0}
    assert plb.record("p", "a", {"held_rms_db": -32.0}, level)["gap_db"] == -12.0
    assert plb.record("p", "a", {"held_rms_db": None}, level)["gap_db"] is None
    assert plb.measure(Path("does-not-exist.f32"))["held_rms_db"] is None


def test_summary_reports_delta_outliers_and_unmeasured_programs():
    rows = [
        {"program": p, "layer": layer, "gap_db": gap}
        for p, a, b in (("x", -12.0, -11.8), ("y", -12.0, -9.0), ("z", None, -9.0))
        for layer, gap in (("a", a), ("b", b))
    ]
    text = "\n".join(plb.summary(rows, 1.0))
    assert "programs: 3, with both layers measured: 2" in text
    assert "median +1.60 dB, range +0.20 to +3.00 dB" in text
    assert "past +-1.0 dB: 1\n  y: +3.00 dB" in text
    assert "not measured: z" in text

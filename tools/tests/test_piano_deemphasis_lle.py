"""Unit tests for the pure helpers of `tools/piano_deemphasis_lle.py`."""

from __future__ import annotations

import numpy as np
import piano_deemphasis_lle as pdl

SAMPLE_STDOUT = (
    "  wwatch smp:0xb2073+5: 1 store sites\n"
    "    pc 0x1c05ea: 20 stores of 0xb2073..=0xb2077\n"
    "  probe smp:0xb2073+5: peak 1.000000, first non-zero tick 0, active ticks 3000, "
    "non-finite 0, last [3ebacd9f 00000000 3f229931 00000000 80000000]\n"
    "  probe smp:0xb20c7+5: peak 1.000000, first non-zero tick 0, active ticks 3000, "
    "non-finite 0, last [3ebacd9f 00000000 3f229931 00000000 80000000]\n"
)


def test_parse_probe_output_and_match_rows() -> None:
    probes, stores = pdl.parse_probe_output(SAMPLE_STDOUT)
    assert stores == [("0x1c05ea", 20)]
    assert pdl.probe_matches_row(probes, 1)
    assert not pdl.probe_matches_row(probes, 0)
    assert not pdl.probe_matches_row(probes, 2)
    assert not pdl.probe_matches_row({}, 1)


def test_band_metrics_zero_for_identical_signals() -> None:
    sr = 48000
    t = np.arange(sr // 2) / sr
    sig = 0.2 * np.sin(2 * np.pi * 440.0 * t) + 0.1 * np.sin(2 * np.pi * 3000.0 * t)
    m = pdl.band_metrics(sig, sr, sig, sr, 0, 9600)
    assert abs(m["level_db"]) < 1e-6
    assert abs(m["colour_db"]) < 1e-6
    assert abs(m["rmse_db"]) < 1e-6
    assert abs(m["lle_centroid_hz"] - m["nat_centroid_hz"]) < 1e-6


def test_band_metrics_detects_brighter_native() -> None:
    sr = 48000
    t = np.arange(sr // 2) / sr
    base = 0.2 * np.sin(2 * np.pi * 220.0 * t)
    lle = base + 0.05 * np.sin(2 * np.pi * 3500.0 * t)
    nat = base + 0.2 * np.sin(2 * np.pi * 3500.0 * t)
    m = pdl.band_metrics(lle, sr, nat, sr, 0, 9600)
    assert m["high_db"] > 5.0
    assert m["colour_db"] > 5.0
    assert m["nat_centroid_hz"] > m["lle_centroid_hz"]


def test_cli_parser_accepts_probe_and_compare() -> None:
    ap = pdl.build_parser()
    ns = ap.parse_args(
        ["compare", "--backup", "b", "--lle-dir", "l", "--bin-dir", "t", "--work", "w"]
    )
    assert ns.cmd == "compare"
    assert ns.off_flag == "--legacy-piano-deemphasis"
    assert ns.on_flag == ""

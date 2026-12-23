import argparse
import csv
import json
import struct

import numpy as np
import pytest
import synth_env_law_census as c


def gap(level=0.0, colour=0.0, tail=0.0, width=0.0):
    return {"level": level, "colour": colour, "tail": tail, "width": width}


def test_excess_counts_only_what_is_over_each_limit():
    assert c.excess(gap(level=3.0, colour=4.0, tail=10.0, width=-10.0)) == 0.0
    assert c.excess(gap(level=-6.0, colour=6.0)) == pytest.approx(1.0 + 0.5)


def test_moved_needs_the_threshold():
    assert not c.moved(gap(), gap(colour=0.2))
    assert c.moved(gap(), gap(tail=-0.3))


def test_summary_counts_better_and_worse_over_the_common_programs():
    gaps = {
        "D": {"a": gap(colour=8.0), "b": gap(colour=4.0), "only_d": gap()},
        "E": {"a": gap(colour=4.0), "b": gap(colour=8.0)},
    }
    rows = {r["variant"]: r for r in c.summarise(gaps, "D")}
    assert rows["E"]["programs"] == 2
    assert (rows["E"]["moved"], rows["E"]["better"], rows["E"]["worse"]) == (2, 1, 1)
    assert rows["D"]["moved"] == 0
    assert rows["E"]["excess"] == pytest.approx(rows["D"]["excess"])


def test_named_rejects_a_missing_directory():
    assert c.named("E=x/y")[0] == "E"
    with pytest.raises(argparse.ArgumentTypeError):
        c.named("E")


def write_wav(path, amp):
    t = np.arange(c.fc.TICKS * 2) / c.au.RATE
    x = np.repeat((amp * np.sin(2 * np.pi * 440 * t))[:, None], 2, axis=1).astype("<f4")
    data = x.tobytes()
    fmt = struct.pack("<HHIIHH", 3, 2, 43402, 43402 * 8, 8, 32)
    body = b"WAVEfmt " + struct.pack("<I", len(fmt)) + fmt
    body += b"data" + struct.pack("<I", len(data)) + data
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(b"RIFF" + struct.pack("<I", len(body)) + body)


def test_main_writes_gaps_of_sounding_programs(tmp_path, capsys):
    work = tmp_path / "w"
    work.mkdir()
    rows = [{"slug": s, "engines": ["synth"], "entry": s} for s in ("p", "quiet")]
    (work / "index.jsonl").write_text("".join(json.dumps(r) + "\n" for r in rows))
    for slug, oracle_amp in (("p", 0.1), ("quiet", 0.0)):
        write_wav(work / "lle" / f"{slug}.wet.wav", oracle_amp)
        (work / "lle" / f"{slug}.wet.json").write_text('{"rc": 0}')
        write_wav(work / "native" / f"{slug}.wet.wav", 0.1)
        write_wav(tmp_path / "e" / "native" / f"{slug}.wet.wav", 0.2)
    (tmp_path / "list").write_text("p\nquiet\nmissing\n")
    out = tmp_path / "out.csv"
    args = ["--work", str(work), "--base", f"D={work}", "--variant", f"E={tmp_path / 'e'}"]
    args += ["--programs", str(tmp_path / "list"), "--level-offset", "0", "--out", str(out)]
    assert c.main(args) == 0
    with out.open() as f:
        got = {(r["variant"], r["slug"]): r for r in csv.DictReader(f)}
    assert set(got) == {("D", "p"), ("E", "p")}
    assert float(got["E", "p"]["level"]) == pytest.approx(6.0, abs=0.1)
    assert float(got["D", "p"]["excess"]) == 0.0
    assert "E      programs 1 moved 1 better 0 worse 1" in capsys.readouterr().out

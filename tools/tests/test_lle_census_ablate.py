from pathlib import Path

import lle_census_ablate as ab


def test_only_synth_only_programs_are_ablated():
    rows = [{"engines": ["synth"]}, {"engines": ["piano", "synth"]}, {"error": "x"}]
    assert ab.synth_programs(rows, (("synth",),)) == [rows[0]]


def test_a_program_the_ablation_does_not_change_is_skipped(tmp_path: Path):
    (tmp_path / "progs").mkdir()
    (tmp_path / "abl").mkdir()
    for name, data in (("same", b"a"), ("diff", b"b")):
        (tmp_path / "progs" / f"{name}.ns4p").write_bytes(b"a")
        (tmp_path / "abl" / f"{name}.ns4p").write_bytes(data)
    rows = [{"program": str(tmp_path / "abl" / f"{n}.ns4p")} for n in ("same", "diff")]
    assert ab.changed(tmp_path, tmp_path / "abl", rows) == [rows[1]]


def test_the_summary_reports_how_much_excess_an_ablation_removes():
    row = {"ablation": "filter", "slug": "p"}
    row |= {f"base_{m}": "0" for m in ab.METRICS} | {"base_colour": "12"}
    row |= {f"abl_{m}": "0" for m in ab.METRICS} | {"abl_colour": "8"}
    line = ab.summarise([row])[-1]
    assert line.startswith("| filter | 1 | 12.0 | 8.0 |")
    assert line.endswith("| 1.0 (50%) |")


def test_a_render_compared_with_itself_has_not_moved(monkeypatch):
    bands = ab.au.np.zeros(len(ab.au.CENTRES))
    sound = {"level": -20.0, "tail": -30.0, "width": -10.0, "bands": bands}
    monkeypatch.setattr(ab.au, "read_wav", lambda path: path)
    monkeypatch.setattr(ab.au, "measure", lambda x: sound)
    assert ab.moved(Path("a"), Path("b")) == 0.0

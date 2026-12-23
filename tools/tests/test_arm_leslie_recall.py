"""Tests for tools/arm_leslie_recall.py on made up captures."""

import gzip

import arm_leslie_recall as alr

LINES = [
    "load 1 PNO 2 1 0xb2f26 0x00000001 0xc0000000",
    "load 2 PNO 2 1 0xb2f26 0x00000002 0xc0000000",
    "load 3 FX 2 1 0xb2f25 0x00000003 0xc0000000",
    "load 4 PNO 2 2 0xb2ffa 0x00000004 0xc0000000",
    "load 5 PNO 2 1 0x12345 0x00000005 0xc0000000",
    "short line",
]


def test_only_the_last_word_of_pno_core_1_counts():
    assert alr.last_words(LINES) == {"horn": 2}


def test_the_table_marks_words_that_were_never_written(tmp_path):
    path = tmp_path / "one.txt.gz"
    with gzip.open(path, "wt") as f:
        f.write("\n".join(LINES))
    header, row = alr.table([path])
    assert header.split()[1:] == list(alr.WORDS)
    cells = row.split()
    assert cells[0] == "one" and cells[2] == "0x2" and cells.count("-") == len(alr.WORDS) - 1


def test_an_empty_directory_fails(tmp_path, capsys):
    assert alr.main([str(tmp_path)]) == 1
    assert "no captures" in capsys.readouterr().err
    with gzip.open(tmp_path / "a.txt.gz", "wt") as f:
        f.write(LINES[0])
    assert alr.main([str(tmp_path)]) == 0
    assert "a - 0x1" in capsys.readouterr().out

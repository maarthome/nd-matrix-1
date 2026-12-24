"""Unit tests for tools/arm_organ_perc.py (pure helpers; the capture needs the firmware)."""

from __future__ import annotations

from pathlib import Path

import arm_organ_perc as op

DATA = Path(__file__).resolve().parents[2] / "docs/research/data"


def test_setting_name_labels_the_four_edits() -> None:
    assert op.setting_name((1, 0, 1, 0)) == "E1H0S1L0"


def test_settings_start_with_everything_off_and_cover_each_edit() -> None:
    assert op.SETTINGS[0] == (0, 0, 0, 0)
    for i in range(4):
        assert any(s[i] == 1 for s in op.SETTINGS)


def test_perc_ids_are_the_four_b3_percussion_edits() -> None:
    assert list(op.PERC_IDS.values()) == [0x16B, 0x177, 0x178, 0x179]


def test_diff_words_reports_changed_and_new_words_only() -> None:
    base = [(1, 10), (2, 20)]
    other = [(1, 10), (2, 21), (3, 30)]
    assert sorted(op.diff_words(base, other)) == [(2, 21, 20), (3, 30, None)]


def test_the_committed_percussion_tables_hold_no_weights() -> None:
    for name in ("compact", "3rd"):
        lines = (DATA / f"organ-percussion-keys-{name}.csv").read_text().splitlines()
        assert lines[0] == "note,key_weight_word,writes,ring_word_0x95501"
        assert all(line.split(",")[2] in ("0", "1") for line in lines[1:])
        assert all(len(line.split(",")) == 4 for line in lines[1:])


def test_the_committed_chord_delta_holds_no_table_words() -> None:
    for line in (DATA / "b3-fw-chord-delta.csv").read_text().splitlines():
        if not line.startswith("M,"):
            continue
        _, address, words = line.split(",", 2)
        for offset in range(len(words.split(" "))):
            word = int(address, 16) + offset
            assert not (0x951F1 <= word < 0x95291 or word in (0xB44C9, 0xB44CB)), hex(word)


def test_the_oracle_words_file_holds_no_table_values() -> None:
    """Window, generator weight, `G` and carrier words are computed from the update file (D128)."""
    lines = (DATA / "organ-percussion-oracle-words.csv").read_text().splitlines()
    assert lines[0] == "case,phase,dm_word,value"
    seen = 0
    for line in lines[1:]:
        _case, _phase, word, value = line.split(",")
        address = int(word, 16)
        table = 0x9510A <= address < 0x95291 or address in (0xB44C9, 0xB44CB)
        assert (value == "") == table, line
        seen += table
    assert seen == 100

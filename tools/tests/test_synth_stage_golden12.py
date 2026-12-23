import re
from pathlib import Path

import synth_stage_golden12 as gold

RUST = Path(__file__).resolve().parents[2] / "crates/nord-core/src/synth/tests_fw_stage_golden12.rs"


def words(text: str, name: str) -> list[int]:
    body = re.search(name + r": \[u32; \d+\] = \[(.*?)\];", text, re.S).group(1)
    return [int(x, 16) for x in re.findall(r"0x[0-9a-f]+", body)]


def test_committed_rust_tables_equal_the_model():
    text = RUST.read_text(encoding="utf-8")
    fresh = gold.rust()
    names = re.findall(r"const (\w+): \[u32;", fresh)
    assert "SINE_OUT" in names and "SYNC_OUT" in names
    for name in names:
        assert words(text, name) == words(fresh, name), name


def test_pulse_rows_carry_their_word():
    assert {r[2] for r in gold.sync_rows(gold.SYNC_WORDS[0])} == {0x55555580}

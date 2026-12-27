"""Pure logic of `arm_fx_defaults.py` (the emulator run needs the local firmware)."""

import struct
from dataclasses import dataclass

import arm_fx_defaults as fd


@dataclass
class Msg:
    chip: str
    core: int
    dm_word: int
    word2: int


def test_last_words_keeps_the_last_message_of_each_address():
    msgs = [Msg("FX", 1, 5, 1), Msg("FX", 2, 5, 2), Msg("FX", 1, 5, 3)]
    assert fd.last_words(msgs) == {("FX", 1, 5): 3, ("FX", 2, 5): 2}


def test_tally_prefers_the_boot_word_over_the_image_word():
    sent = {("FX", 1, 0): 7, ("FX", 1, 1): 8, ("FX", 1, 2): 9, ("FX", 1, 3): 4}
    boot = {("FX", 1, 0): 7, ("FX", 1, 1): 0}
    image = {("FX", 1, 0): 0, ("FX", 1, 2): 9, ("FX", 1, 3): 5}.get
    assert fd.tally(sent, boot, image) == fd.Tally(1, 1, 1, 1)


def test_image_reader_reads_the_word_at_four_times_the_address():
    mem = struct.pack("<3I", 10, 11, 12)
    read = fd.image_reader({("FX", 1): mem})
    assert read(("FX", 1, 2)) == 12
    assert read(("FX", 1, 3)) is None
    assert read(("PNO", 1, 0)) is None


def test_summarise_adds_units_and_the_csv_holds_counts_only():
    row = dict(field="reverb_mix", kind="piano", mode="q16", boot_same=1, boot_differ=0)
    rows = [row | dict(unit=u, image_same=0, image_differ=2, cell_is_default=1) for u in (4, 5)]
    assert fd.summarise(rows) == {("reverb_mix", "q16"): fd.Tally(2, 0, 0, 4)}
    text = fd.rows_csv(rows)
    assert text.splitlines()[0] == ",".join(fd.FIELDS)
    assert len(text.splitlines()) == 3


def test_the_eight_chain_words_are_the_table_of_the_engine():
    assert [p[0] for p in fd.PARAMS] == [
        "mod1_amount",
        "mod2_amount",
        "eq_mid_freq_hz",
        "comp_amount",
        "delay_time_ms",
        "delay_mix",
        "delay_feedback",
        "reverb_mix",
    ]

"""Tests of tools/pru_delay.py helpers (synthetic memory, no firmware)."""

import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import pru_delay as pd  # noqa: E402
from pru_emu import Pru  # noqa: E402


def test_record_and_position_live_in_data_ram():
    pru = Pru(b"", {})
    pd.set_record(pru, 3, 2000, 1000, 15, 6)
    assert pru.peek(pd.DRAM + 8 + 36, 12) == bytes.fromhex("d0070000e80300000f000600")
    pru.poke(pd.DRAM + 0x80 + 12, b"\x10\x27\x00\x00")
    assert pd.position(pru, 3) == 10_000


def test_weights_are_the_two_byte_stores_to_the_dsp():
    pru = Pru(b"", {})
    pru.stores = [(pd.DSP, b"\x0f\x00"), (pd.DSP + 4, bytes(8)), (pd.DRAM, b"\x01\x00")]
    assert pd.weights(pru) == [15]


def test_synth_records_carry_the_pair_flag():
    assert pd.flags_of(pd.SYNTH) & pd.PAIR_FLAG and not pd.flags_of(pd.PIANO) & pd.PAIR_FLAG


def test_time_constant_of_the_glide_pole():
    factor = (8190 / 8192) ** 4096
    assert math.isclose(pd.time_constant_s(factor, 4096, 43_402.344), 0.09436, rel_tol=1e-3)

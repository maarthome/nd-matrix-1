"""`arm_leslie_cab`: the 24-bit fraction, the lag order and the mismatch count."""

import struct

import arm_leslie_cab as m


def f32(bits: int) -> float:
    return struct.unpack("<f", struct.pack("<I", bits))[0]


def test_a_24_bit_word_is_a_signed_fraction():
    assert f32(m.q23_bits(0x00400000)) == 0.5
    assert f32(m.q23_bits(0x00C00000)) == -0.5
    assert f32(m.q23_bits(0xFF400000)) == 0.5


def test_the_table_is_newest_first_and_dm_is_oldest_first():
    code = struct.pack("<3I", 1, 2, 3)
    bits = m.lag_bits(code, m.LOAD_BASE, 3)
    assert len(bits) == m.LAGS and bits[3:] == [0] * (m.LAGS - 3)
    boot = {0x100 + m.LAGS - 1 - lag: bits[lag] for lag in range(3)}
    assert m.mismatches(code, boot, m.LOAD_BASE, 3, 0x100) == 0
    boot[0x100 + m.LAGS - 1] ^= 1
    assert m.mismatches(code, boot, m.LOAD_BASE, 3, 0x100) == 1

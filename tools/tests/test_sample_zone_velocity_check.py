import struct
import zlib

import sample_zone_velocity_check as szv


def record(root, low, high, vel=(1, 127)):
    return szv.edit(bytes([root]) + bytes(15), (low, high), vel)


RECORDS = [record(62, 61, 63), record(60, 60, 60), record(58, 57, 59)]


def sample():
    payload = bytearray(szv.RECORDS_AT) + b"".join(RECORDS)
    payload[szv.COUNT_AT : szv.RECORDS_AT] = struct.pack(">H", len(RECORDS))
    data = bytearray(0x2C) + b"\0map" + bytes(8) + payload
    data[24:28] = struct.pack("<I", zlib.crc32(data[0x2C:]))
    return bytes(data)


def test_records_are_found_and_rewritten_with_a_new_checksum():
    data = sample()
    offset = szv.records_offset(data, 3)
    assert szv.read_records(data, offset, 3) == RECORDS
    out = szv.rewrite(data, offset, RECORDS[::-1])
    assert szv.read_records(out, offset, 3) == RECORDS[::-1]
    assert out[24:28] == struct.pack("<I", zlib.crc32(out[0x2C:]))


def test_variants_put_two_zones_on_the_key_and_swap_their_order():
    out = szv.variants(RECORDS, 60)
    covering = [r for r in out["lower_soft"] if r[szv.LOW] <= 60 <= r[szv.HIGH]]
    assert [(r[0], r[13], r[15]) for r in covering] == [(60, 64, 127), (58, 1, 63)]
    swapped = [r[0] for r in out["lower_soft_swapped"]]
    assert swapped == [62, 58, 60]
    assert (out["gap"][1][13], out["gap"][1][15]) == (100, 127)
    assert out["stock"] == RECORDS

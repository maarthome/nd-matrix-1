"""`tools/sample_tune_check.py`: the program patch and the verdict, on synthetic data."""

import struct
import zlib

import sample_tune_check as stc


def word(value: float) -> int:
    return int.from_bytes(struct.pack(">f", value), "big")


def test_the_patch_writes_both_fields_and_renews_the_checksum():
    got = stc.set_tune(bytes(900), -5, 30)
    assert (stc.read_field(got, stc.COARSE), stc.read_field(got, stc.FINE)) == (-5, 30)
    assert int.from_bytes(got[24:28], "little") == zlib.crc32(got[0x2C:])
    # nothing outside the checksum and the two fields
    changed = {i for i, byte in enumerate(got) if byte and not 24 <= i < 28}
    bits = range(stc.FINE[0], stc.COARSE[0] + stc.COARSE[1])
    assert changed <= {i // 8 for i in bits}
    assert stc.read_field(stc.set_tune(got, 0, 0), stc.COARSE) == 0


def test_the_verdict_wants_the_shifted_entry_and_the_scaled_word():
    same = {"entry": 1, "word": word(0.004)}
    shifted = {"entry": 2, "word": word(0.005)}
    good = {"entry": 2, "word": word(0.004 * 2 ** (-50 / 1200))}
    assert stc.verdict(good, same, shifted, 50) == (True, True)
    assert stc.verdict({"entry": 1, "word": same["word"]}, same, shifted, 50) == (False, False)


def fake_run(program: bytes, key: int) -> dict:
    """A firmware that takes the coarse into the entry and the fine into the word."""
    coarse, fine = stc.read_field(program, stc.COARSE), stc.read_field(program, stc.FINE)
    return {"entry": key + coarse, "word": word(0.004 * 2 ** (-fine / 1200))}


def test_every_variant_is_counted():
    lines, failed = stc.check(bytes(900), fake_run)
    assert failed == 0 and len(lines) == len(stc.VARIANTS)
    ignores_tune = lambda _, key: {"entry": key, "word": word(0.004)}  # noqa: E731
    assert stc.check(bytes(900), ignores_tune)[1] == len(stc.VARIANTS)

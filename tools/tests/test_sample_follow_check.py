"""`tools/sample_follow_check.py`: the patch, the slot rules and the verdicts, on a fake voice."""

import zlib
from collections import Counter

import sample_follow_check as sfc
import sample_pitch_census as spc
import sample_tune_check as stc


def test_the_patch_writes_the_named_fields_and_renews_the_checksum():
    got = sfc.patch(bytes(900), legato=1, glide=90)
    assert stc.read_field(got, sfc.FIELDS["glide"]) & 127 == 90
    assert stc.read_field(got, sfc.FIELDS["legato"]) != 0
    assert stc.read_field(got, sfc.FIELDS["mono"]) == 0
    assert int.from_bytes(got[24:28], "little") == zlib.crc32(got[0x2C:])


def test_the_slot_rules():
    assert sfc.slot_keys(72) == [48, 60, 72, 84]
    assert sfc.slot_keys(36) == [36, 48, 60, 84]
    assert sfc.slot_keys(100) == [64, 76, 88, 100]
    assert [sfc.slot_of(x) for x in (-9, 6, 7, 18, 19, 99)] == [0, 0, 1, 1, 2, 3]


def test_voices_keeps_silent_slots_and_playing_skips_them():
    words = {spc.TABLE: 0x8316, spc.STEP: 0x200_0000, spc.STEP + spc.STEP_STRIDE: 0x19C_FC22}
    stdout = "".join(f"probe sy:0x{a:x}+1: 1 change, last [{w:08x}]\n" for a, w in words.items())
    msgs = "".join(f"--msg 1:0x{spc.word_address(v):x}=0x3c74da00\n" for v in (0, 1))
    state = sfc.voices(stdout, msgs)
    assert [(v["voice"], v["entry"]) for v in state] == [(0, 790), (1, 0)]
    assert [slot for slot, _ in sfc.playing(state)] == [1]
    assert sfc.sent(msgs) == Counter({f"0x{spc.word_address(v):x}=0x3c74da00": 1 for v in (0, 1)})


def fake_run(program: bytes, keys, ticks):
    """A firmware that follows the rules: the step of a key doubles per octave over its zone."""
    legato, glide, vibrato = (
        stc.read_field(program, sfc.FIELDS[f]) != 0 for f in ("legato", "glide", "vibrato")
    )
    first, pitch = keys[0], keys[-1] + stc.read_field(program, stc.COARSE)
    if glide:
        pitch = min(72.0, 48 + (ticks - 2600) / 250)
    ladder = sfc.slot_keys(first) if legato else [keys[-1]] * 4
    slot = sfc.slot_of(pitch - ladder[0]) if legato else 0
    step = 2**24 * 2 ** ((pitch - ladder[slot]) / 12)
    if vibrato:
        step += ticks
    state = [
        {
            "voice": v,
            "word": ladder[v],
            "entry": int(pitch * 66),
            "step": int(step) if v == slot else sfc.IDLE[1],
        }
        for v in range(4)
    ]
    return state, Counter({"note": 1})


def test_a_firmware_that_follows_the_rules_passes_every_line():
    lines, failed = sfc.check(sfc.Case(bytes(900), fake_run))
    assert failed == 0, lines
    assert len(lines) == len(sfc.LEGATO) + len(sfc.GLIDE_TICKS) + 3


def test_a_firmware_that_never_moves_is_caught():
    def stuck(program, keys, ticks):
        return fake_run(sfc.patch(program, legato=0, glide=0, vibrato=0), keys[:1], ticks)

    lines, failed = sfc.check(sfc.Case(bytes(900), stuck))
    assert failed > len(sfc.LEGATO) / 2, lines

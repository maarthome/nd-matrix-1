"""Word handling of `tools/fx_mod2_variation.py` on synthetic messages (no firmware)."""

import struct
from pathlib import Path

import fx_mod2_variation as mv
import pytest

I1 = 0x40
REPO = Path(mv.__file__).resolve().parent.parent
VIBE_RS = REPO / "crates/nord-core/src/fx/fw_vibe_stage.rs"


def test_sequences_end_on_the_variation():
    assert mv.sequences(3) == ((3,), (2, 3), (2, 0, 3))
    assert all(seq[-1] == 7 for seq in mv.sequences(7))


def test_anchor_finds_the_context_from_the_polynomial_word():
    offset, word = mv.VARIATIONS[7].anchor
    assert mv.anchor([(I1 + offset, word), (I1 - 2, 0)], 7) == I1
    with pytest.raises(ValueError):
        mv.anchor([(I1, 0)], 7)
    with pytest.raises(ValueError):
        mv.anchor([(I1, word), (I1 + 1, word)], 7)


def test_power_on_prefers_the_boot_message_over_the_image():
    image = struct.pack("<4I", 10, 11, 12, 13)
    boot = mv.script_words("1 0x2 0x99\n1 0x2 0x63\nnot a message\n")
    assert boot == {2: 0x63}
    assert mv.power_on(image, boot, 2) == 0x63
    assert mv.power_on(image, boot, 3) == 13


def test_final_words_keep_the_power_on_value_until_a_step_writes():
    start = {-3: 7, -8: 1}
    assert mv.final_words([[(I1 + 3, 5)]], I1, start) == start
    steps = [[(I1 - 3, 1)], [(I1 - 3, 0), (I1 - 9, 2)]]
    assert mv.final_words(steps, I1, start) == {-3: 0, -8: 1}


def test_patched_replaces_only_the_variation_words():
    words = mv.VARIATIONS[7].words
    install = [(I1 + o, 0x1234) for o in words] + [(I1, 7)]
    out = dict(mv.patched(install, I1, 7))
    assert out[I1] == 7
    assert all(out[I1 + o] == w for o, w in words.items())
    with pytest.raises(ValueError):
        mv.patched([(I1, 7)], I1, 7)


def test_the_vibe_words_are_those_of_the_rust_stage():
    table = VIBE_RS.read_text().split("const VARIATION_WORDS")[1].split("];")[0]
    rows = [r.strip("(), ") for r in table.split("= [")[1].split("\n") if r.strip()]
    words = {}
    for row in rows:
        offset, word = (v.strip() for v in row.split(","))
        words[int(offset)] = int(word.replace("_", ""), 0)
    assert words == mv.VARIATIONS[7].words


def test_captured_steps_drops_noise_and_rejects_a_faulted_call():
    import arm_edit_capture as cap

    message = cap.ae.Message
    keep = message(**{f: 1 for f in message.__dataclass_fields__})
    noise = {(keep.chip, keep.core, keep.path, keep.dm_word)}
    assert mv.captured_steps(lambda _: ([keep], [], ""), [3], set(), "t") == [[(1, 1)]]
    assert mv.captured_steps(lambda _: ([keep], [], ""), [3], noise, "t") == [[]]
    with pytest.raises(RuntimeError, match="t value 4: fault"):
        mv.captured_steps(lambda _: ([keep], [], "fault"), [4], set(), "t")

"""Tests of `tools/fx_delay_level.py` against short `sharc-fx` vectors of both delay routines."""

from __future__ import annotations

import fx_delay_level as m
import pytest

# Vectors of `sharc-fx` on the synthetic input below with the smoothing word at 0.9: per call the
# meters and ratio (`STATE_OFFSETS`), and the line words (`line_addresses`).
STATE = {
    "synth": [
        [0x3EFFF2E4, 0x3F000000, 0, 0, 0x3F800000, 0x3F800000],
        [0x40400000, 0x403FF62B, 0x3EA3D21E, 0x3E99C2F8, 0x3FC00000, 0x3FC00000],
        [0x403FEC56, 0x403FE282, 0x3FE893E3, 0x3FD59B13, 0x3FC00000, 0x3FC00000],
        [0x403FD8AE, 0x403FCEDB, 0x3FE87C11, 0x3FD58532, 0x3FB3D832, 0x3FB3D832],
    ],
    "organ": [
        [0x3F000000, 0x3F000000, 0, 0, 0x3F800000, 0x3F800000],
        [0x3FC00000, 0x40400000, 0x3EA3DA83, 0x3E99CAD9, 0x3FC00000, 0x3FC00000],
        [0x3FBFF62B, 0x403FF62B, 0x3F37CC75, 0x3FAF7CC6, 0x3FC00000, 0x3FC00000],
        [0x3FBFEC56, 0x403FEC56, 0x3F37C30B, 0x3FAF73C9, 0x3FB622E3, 0x3FB622E3],
    ],
}
LINE = {
    "synth": [
        [0, 0, 0, 0],
        [0x20FCA8FC, 0x2E6BAF5C, 0x1BB4A706, 0xAD4B1DE0],
        [0x3B88B280, 0x297DB75B, 0xC20332D0, 0xBB4F42E7],
        [0xA897409D, 0x88C42DDF, 0x12F70C76, 0x168F9959],
    ],
    "organ": [
        [0, 0],
        [0x20FCA8FC, 0x2E6BAF5C],
        [0x403AB89E, 0x2D63B868],
        [0xBC95A2DB, 0xACBE0E06],
    ],
}
FAST = m.f32(0.9)


def inputs(blocks: int) -> list[list[float]]:
    levels = (0.5, 3.0, 0.002, 0.2)
    return [
        [m.f32(levels[n] * ((i * 3 + n) % 5 - 2) / 2) for i in range(4 * blocks)] for n in range(4)
    ]


def oracle(name: str) -> list[dict[int, int]]:
    addresses = [a for block in m.line_addresses(name) for a in block]
    return [
        {m.CTX + o: w for o, w in zip(m.STATE_OFFSETS, state, strict=True)}
        | dict(zip(addresses, line, strict=True))
        for state, line in zip(STATE[name], LINE[name], strict=True)
    ]


@pytest.mark.parametrize("name", ["synth", "organ"])
def test_model_matches_the_oracle_vectors(name):
    blocks = m.UNITS[name].blocks
    worst = m.compare(name, oracle(name), inputs(blocks), FAST)
    assert m.agrees(worst), worst
    assert worst["ratio_max"] == m.RATIO_HI


def test_the_synth_vectors_reject_one_block_a_call():
    worst = m.compare("synth", oracle("synth"), inputs(2), FAST, blocks=1)
    assert not m.agrees(worst)


def test_a_wrong_line_word_is_reported():
    calls = oracle("organ")
    calls[2][m.ORGAN_LINE + 1] ^= 0x100
    assert m.compare("organ", calls, inputs(1), FAST)["lane"] == 0x100


def test_blocks_and_line_addresses_follow_the_unit():
    assert [m.UNITS[n].blocks for n in ("synth", "organ")] == [2, 1]
    assert m.line_addresses("synth") == [[0xC0180, 0xC0181], [0xC0194, 0xC0195]]
    assert m.line_addresses("organ") == [[0xC0800, 0xC0801]]


def test_the_command_line_runs_every_call_on_one_state():
    args = m.oracle_args("organ", [[0.0] * 4, [0.5] * 4])
    assert args[args.index("--call") + 1] == "0x1208d9"
    assert args[args.index("--calls") + 1] == "2"
    assert f"1:{m.FRAMES:#x}=0x3f000000" in args
    # the organ write pointer is rewound before each call
    assert f"1:{m.CTX + 27:#x}={m.ORGAN_LINE:#x}" in args
    assert not any(a.startswith(f"1:{m.CTX + 27:#x}=") for a in m.oracle_args("synth", [[0.0] * 8]))


def test_dumps_are_read_per_call():
    out = "booted\ncall 0: 1 steps\ndump c1d11 3f800000 1e0\ncall 1: 1 steps\ndump c1d11 0 0e0\n"
    assert m.parse_calls(out) == [{0xC1D11: 0x3F800000}, {0xC1D11: 0}]


def test_the_signal_steps_through_the_levels():
    calls = m.signal(70, 2, 1)
    assert len(calls) == 70 and len(calls[0]) == 8
    assert max(map(abs, calls[0])) <= m.LEVELS[0]
    assert max(map(abs, calls[35])) > 1.0
    assert calls[-1] == [0.0] * 8
    assert calls == m.signal(70, 2, 1)


@pytest.mark.parametrize("word", [0x7FC00000, 0xFFFFFFFF, 0x7F800000])
def test_a_state_word_that_is_not_finite_is_rejected(word):
    calls = oracle("organ")
    calls[1][m.CTX + m.STATE_OFFSETS[0]] = word
    worst = m.compare("organ", calls, inputs(1), FAST)
    assert not m.agrees(worst), worst

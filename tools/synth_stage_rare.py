#!/usr/bin/env python3
"""Bit-exact models of the four ANALOG stages no factory program selects (ORG core 2).

SUB OSC wave 1 `0x121867`, SUB OSC wave 2 `0x1219C3`, SYNC wave 0 `0x12255D` and SHAPE SINE
wave 6 `0x1230DF` (wave to stage map: `docs/research/data/synth-wave-types.csv`). Listings
`0x2430CE..0x243386`, `0x243386..0x24356A`, `0x244ABA..0x244DBA` and `0x2461BE..0x24654A`
(`docs/research/synth-stage-models-rare.md`). Each runs two oscillator passes (`inc1` / `phase1`,
then `inc2` / `phase2`) and the common two-lane mix. `x_k = phase + k inc`, `s = DM(-5, I2)`:

    SUB 1   saw(4 u, inc, 1 - s) + pulse(u, inc / 4, 0xC0000000, s), u advances inc / 4
    SUB 2   saw(2 u, inc, 1 - s) + s fade(f / 2) sine(u + 1/4), u advances inc / 2
    SYNC 0  (0.5 - 0.5 sine(x)) sine(h x) + K, h = T(s), K = sine(h + 1/4) / (2 pi h (1 - h^2))
    SS 6    sine(x + 1/4) / (1 + k^2 + 2 k sine(2 x)), k = s max(0, 0.98 - 8 a)

`sine` is the helper `0x12522E`, `saw` and `pulse` the helpers `0x12501F` and `0x1250C9`.
"""

from __future__ import annotations

import synth_stage_shape_sine as ss
import synth_stage_sync as sync
import synth_stage_sync1 as sync1
import synth_stage_sync3 as s3
import synth_wave_model as m

# VERIFIED (listings above, oracle 1600 of 1600 words per stage): the stage constants.
QUARTER = 0x40000000  # a quarter cycle of the sine phase word
SUB1_WIDTH = 0xC0000000  # pulse width word of SUB OSC wave 1
SUB1_MIX = 0x3E19999A  # 0.15: the SUB 1 level falls as `1 - 0.15 s`
SS6_A, SS6_B, SS6_C = 0x3F30F34B, 0x3E6BEF0F, 0x400AE2EB  # the fade of SHAPE SINE 6
SS6_LIMIT = 0x3F7AE148  # 0.98
SS6_SLOPE = 0x41000000  # 8.0
SS6_LEVEL = 0x3F333333  # 0.7: the level falls as `1 - 0.7 k`
PI = 0x40490FDB


def phases(phase: int, inc: int) -> list[int]:
    """The four phase words `phase + k inc` of one block."""
    return [m.u32(phase + k * inc) for k in (1, 2, 3, 4)]


def increments(ln: m.Lane) -> tuple[int, int]:
    """`(inc1, inc2) = FIX(f rho, 31)`."""
    f = m.ld(ln.pitch)
    return m.fix(m.mul(f, m.ld(ln.ratio1)), 31), m.fix(m.mul(f, m.ld(ln.ratio2)), 31)


def run(lanes: list[m.Lane], osc, scales: list[m.X]):
    """Both oscillator passes of both lanes and the common mix.

    `osc(ln, phase, inc)` returns `(four samples, new phase)`.
    """
    incs = [increments(ln) for ln in lanes]
    o1 = [osc(ln, ln.phase1, c[0]) for ln, c in zip(lanes, incs, strict=True)]
    o2 = [osc(ln, ln.phase2, c[1]) for ln, c in zip(lanes, incs, strict=True)]
    out = m.mix_lanes(lanes, o1, o2, scales)
    if any(scale == 0 for scale in scales):
        # VERIFIED (oracle, SYNC 0 above the fade): a level of 0 keeps the sign of the mix, `-0.0`.
        signs = m.mix_lanes(lanes, o1, o2, [m.ONE, m.ONE])
        for i, scale in enumerate(scales):
            if scale == 0:
                out[i] = [w & 0x80000000 for w in signs[i]]
    return out, [o[1] for o in o1], [o[1] for o in o2]


def sub1_osc(ln: m.Lane, phase: int, inc: int):
    s = m.ld(ln.spread)
    quarter = sync1.ssfr(inc, 0x20000000)
    pulse, new_phase = m.pulse_helper(phase, quarter, SUB1_WIDTH, amp=s)
    saw, _ = m.saw_helper(m.u32(4 * phase), inc, amp=m.sub(m.ONE, s))
    return [m.add(sw, pu) for sw, pu in zip(saw, pulse, strict=True)], new_phase


def stage_sub1(lanes: list[m.Lane]):
    """Stage `0x121867` (SUB OSC wave 1)."""
    mix = m.ld(SUB1_MIX)
    scales = [m.mul(m.ld(ln.out_gain), m.sub(m.ONE, m.mul(mix, m.ld(ln.spread)))) for ln in lanes]
    return run(lanes, sub1_osc, scales)


def sub2_osc(ln: m.Lane, phase: int, inc: int):
    s = m.ld(ln.spread)
    level = m.ld(m.st(s3.fade(m.mul(m.ld(ln.pitch), m.HALF))))
    amp = m.mul(s, level)
    ph = phases(phase, sync1.ssfr(inc, 0x40000000))
    sine = [m.ld(m.st(m.mul(ss.sine_of_word(m.u32(x + QUARTER)), amp))) for x in ph]
    saw, _ = m.saw_helper(m.u32(2 * phase), inc, amp=m.sub(m.ONE, s))
    return [m.add(sw, sn) for sw, sn in zip(saw, sine, strict=True)], ph[3]


def stage_sub2(lanes: list[m.Lane]):
    """Stage `0x1219C3` (SUB OSC wave 2)."""
    return run(lanes, sub2_osc, [m.ld(ln.out_gain) for ln in lanes])


def sync0_setup(ln: m.Lane, words: list[int], inc1: int) -> tuple[m.X, m.X, m.X]:
    """`(h stored, K stored, g stored)` of one lane."""
    h = sync.lookup(ln.spread, words)
    word = m.u32(m.u32(m.fix(h, 26)) << 5)
    num = ss.sine_of_word(m.u32(word + QUARTER))
    d = m.mul(m.sub(m.ONE, m.mul(h, h)), h)
    d = m.mul(d, m.ld(PI))
    d = m.add(d, d)
    if d == 0:  # `h = 0` or `h = 1`
        num, d = m.ONE, m.X(4)
    k = m.ld(m.st(m.recip_refined(d, num)))
    h_mem = m.ld(m.st(h))
    g = m.ld(m.st(s3.fade(m.mul(m.flt(inc1, -31), h_mem))))
    return h_mem, k, g


def stage_sync0(lanes: list[m.Lane], words: list[int] | None = None):
    """Stage `0x12255D` (SYNC wave 0)."""
    words = words or sync.table()
    sts = {id(ln): sync0_setup(ln, words, increments(ln)[0]) for ln in lanes}

    def osc(ln: m.Lane, phase: int, inc: int):
        h, k, _ = sts[id(ln)]
        ph = phases(phase, inc)
        out = []
        for x in ph:
            y = m.u32(m.fix(m.mul(m.flt(x, -37), h), 31) << 6)
            synced = m.ld(m.st(ss.sine_of_word(y)))
            window = m.sub(m.mul(ss.sine_of_word(x), -m.HALF), -m.HALF)
            out.append(m.add(m.mul(window, synced), k))
        return out, ph[3]

    scales = [m.mul(sts[id(ln)][2], m.ld(ln.out_gain)) for ln in lanes]
    return run(lanes, osc, scales)


def ss6_setup(ln: m.Lane, inc1: int) -> tuple[m.X, m.X, m.X, m.X]:
    """`(1 + k^2 stored, 2 k stored, g stored, g2 stored)` of one lane."""
    a = m.flt(inc1, -31)
    a_const, b, c = m.ld(SS6_A), m.ld(SS6_B), m.ld(SS6_C)
    g = m.ld(m.st(m.mul(m.add(m.clip(m.sub(a_const, a), b), b), c)))
    room = m.sub(m.ld(SS6_LIMIT), m.mul(a, m.ld(SS6_SLOPE)))
    k = m.mul(max(room, m.X(0)), m.ld(ln.spread))
    g2 = m.ld(m.st(m.sub(m.ONE, m.mul(k, m.ld(SS6_LEVEL)))))
    one_k2 = m.ld(m.st(m.add(m.mul(k, k), m.ONE)))
    two_k = m.ld(m.st(m.add(k, k)))
    return one_k2, two_k, g, g2


def stage_shape_sine6(lanes: list[m.Lane]):
    """Stage `0x1230DF` (SHAPE SINE wave 6)."""
    sts = {id(ln): ss6_setup(ln, increments(ln)[0]) for ln in lanes}

    def osc(ln: m.Lane, phase: int, inc: int):
        one_k2, two_k, _, _ = sts[id(ln)]
        ph = phases(phase, inc)
        out = []
        for x in ph:
            num = m.ld(m.st(ss.sine_of_word(m.u32(x + QUARTER))))
            d = m.add(one_k2, m.mul(ss.sine_of_word(m.u32(2 * x)), two_k))
            out.append(m.recip_refined(d, num))
        return out, ph[3]

    scales = [m.mul(m.mul(sts[id(ln)][2], sts[id(ln)][3]), m.ld(ln.out_gain)) for ln in lanes]
    return run(lanes, osc, scales)

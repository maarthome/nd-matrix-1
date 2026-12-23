#!/usr/bin/env python3
"""The level stage of the synth and organ delay routines against the SHARC oracle (`ns4-fxdr`).

The piano routine `0x1206B0` has a word for word port. The synth routine `0x1208AF` (FX core 1
image) handles two blocks of two stereo frames a call, the organ routine `0x1208D9` (PNO image,
core 1) one. This calls a routine many times in `sharc-fx`, on synthetic words and input, and
compares what it leaves with the model of `fw_delay_line`: the level ratio is smoothed once a call,
the peak meters update once a block, and each line word is `fpack(fed * ratio)`. The read side
stays silent, so the sends of a block are its input and the next call feeds them back.

    cargo build --release -p nord-sharc --bin sharc-fx
    python tools/fx_delay_level.py synth fx_core1_sram.bin
    python tools/fx_delay_level.py organ pno_core1_sram.bin

Findings: `docs/research/fx-delay-line.md` s5. Only derived numbers are printed (D20, D128).
"""

from __future__ import annotations

import argparse
import math
import random
import struct
import subprocess
import tempfile
from dataclasses import dataclass, field
from pathlib import Path

from fx_pe import fpack


@dataclass(frozen=True)
class Unit:
    routine: int
    ret: int
    # A `BIT SET MODE1` of the same image that turns SIMD on.
    simd_on: str
    blocks: int
    # Words the routine needs beyond the common ones, as `{offset from I1: word}`.
    words: dict[int, int] = field(default_factory=dict)


CTX, FRAMES, SENDS = 0xC1D0A, 0xC0458, 0xC0480
# The synth routine writes each block through pass pointers; the organ one through a ring whose
# base `c[26]`, write pointer `c[27]` and length `c[33]` are context words.
SYNTH_LINE, BLOCK_STEP = 0xC0180, 0x14
ORGAN_LINE, ORGAN_LEN = 0xC0800, 0x40
SHAPER = 0xC0700
UNITS = {
    "synth": Unit(0x1208AF, 0x120AB4, "0x121312:0x121315", 2),
    "organ": Unit(
        0x1208D9,
        0x120B35,
        "0x1211AB:0x1211AE",
        1,
        {20: 0, 26: ORGAN_LINE, 27: ORGAN_LINE, 33: ORGAN_LEN},
    ),
}
FLOOR, RATIO_LO, RATIO_HI = 0.01, 0.25, 1.5
# Damping poles of the run (high pass, low pass); any stable pair does.
POLES = (0.97, -0.24)
# Words of the meters (sends L R, fed L R) and of the ratio (L R), as offsets from `I1`.
STATE_OFFSETS = (7, 8, 9, 0xA, 0xC, 0xD)


def f32(v: float) -> float:
    return struct.unpack("<f", struct.pack("<f", v))[0]


def bits(v: float) -> int:
    return struct.unpack("<I", struct.pack("<f", v))[0]


def value(word: int) -> float:
    return struct.unpack("<f", struct.pack("<I", word))[0]


# `0x3F7FF2E4`: meter decay `c[0xB]` and ratio smoothing `c[0xE]` of the image.
SMOOTHING = value(0x3F7FF2E4)


def context_words(unit: Unit, ratio_k: float) -> dict[int, int]:
    """`{offset from I1: word}`: a pure `g_in` send matrix, no shaper, identity interpolation,
    the two damping poles, the ratio clamps and a clean state."""
    a1, a2 = POLES
    floats = {o: 0.0 for o in range(-0x20, 0x26)}
    for o in (-0x1B, -0x14, -1, 4, 0xC, 0xD):
        floats[o] = 1.0
    floats[-0xB] = floats[-7] = a1
    floats[-0xA] = floats[-6] = a2
    floats[0xB], floats[0xE] = SMOOTHING, ratio_k
    floats[0x24], floats[0x25] = RATIO_HI, RATIO_LO
    words = {o: bits(v) for o, v in floats.items()}
    # pointers and integers: shaper table and controls, offsets, shifts, the send buffer
    words |= {o: 0 for o in (-0x1E, -0x1D, -0x1C, -0xC, 0x10, 0x11, 0x12, 0x13)}
    words |= {6: SHAPER, 0xF: SENDS}
    return words | unit.words


class Model:
    """The level stage, one instance per layer."""

    def __init__(self, blocks: int, ratio_k: float = SMOOTHING) -> None:
        self.blocks = blocks
        self.k = f32(ratio_k)
        self.ratio = [1.0, 1.0]
        self.sends_meter = [0.0, 0.0]
        self.fed_meter = [0.0, 0.0]
        self.states = [[0.0, 0.0], [0.0, 0.0]]
        self.sends = [0.0] * (4 * blocks)

    def _cascade(self, ch: int, x: float) -> float:
        """High pass then low pass, both first order: the damping of the feedback path."""
        a1, a2 = f32(POLES[0]), f32(POLES[1])
        state = self.states[ch]
        v = (1.0 + a1) / 2.0 * x
        y1 = state[0] + v
        state[0] = y1 * a1 - v
        u = (1.0 + a2) / 2.0 * y1
        y2 = state[1] + u
        state[1] = u - y2 * a2
        return y2

    def call(self, x: list[float]) -> list[list[tuple[int, int]]]:
        """One call on the input `x` (`[l0, r0, l1, r1]` per block); returns the two line words
        of each block as `(left, right)` lanes."""
        num = min(max(*self.sends_meter, f32(FLOOR)), 1.0)
        ratio = num / max(*self.fed_meter, f32(FLOOR))
        self.ratio = [
            min(max(ratio - ratio * self.k + r * self.k, RATIO_LO), RATIO_HI) for r in self.ratio
        ]
        line = []
        decay = f32(SMOOTHING)
        for b in range(self.blocks):
            old = self.sends[4 * b : 4 * b + 4]
            fed = [[self._cascade(ch, old[2 * n + ch]) for ch in (0, 1)] for n in (0, 1)]
            for ch in (0, 1):
                peak = max(abs(fed[0][ch]), abs(fed[1][ch]))
                self.fed_meter[ch] = max(self.fed_meter[ch] * decay, peak)
            line.append(
                [tuple(fpack(bits(fed[n][ch] * self.ratio[ch])) for ch in (0, 1)) for n in (0, 1)]
            )
            new = x[4 * b : 4 * b + 4]
            for ch in (0, 1):
                peak = max(abs(new[ch]), abs(new[2 + ch]))
                self.sends_meter[ch] = max(self.sends_meter[ch] * decay, peak)
            self.sends[4 * b : 4 * b + 4] = new
        return line


# Input levels of the run: under the 0.01 floor, over the cap at 1, far enough over it to reach
# the lower ratio clamp, and silence.
LEVELS = (0.002, 0.3, 2.0, 8.0, 0.05, 0.6, 0.0)


def signal(calls: int, blocks: int, seed: int) -> list[list[float]]:
    """Input of each call: noise whose level steps through `LEVELS`."""
    rng = random.Random(seed)
    step = max(1, math.ceil(calls / len(LEVELS)))
    return [
        [
            f32(LEVELS[min(n // step, len(LEVELS) - 1)] * rng.uniform(-1, 1))
            for _ in range(4 * blocks)
        ]
        for n in range(calls)
    ]


def line_addresses(name: str) -> list[list[int]]:
    """The two addresses each block of a call writes."""
    if name == "synth":
        return [[SYNTH_LINE + BLOCK_STEP * b + n for n in (0, 1)] for b in range(2)]
    return [[ORGAN_LINE, ORGAN_LINE + 1]]


def oracle_args(name: str, inputs: list[list[float]], ratio_k: float = SMOOTHING) -> list[str]:
    """`sharc-fx` arguments after the image: one call per entry of `inputs`, state kept."""
    unit = UNITS[name]
    args = ["--pre", unit.simd_on, "--call", hex(unit.routine), "--until", hex(unit.ret)]
    for reg in (f"I0={FRAMES:#x}", f"I1={CTX:#x}", "M0=0", "M1=1", "M2=2", "M8=0", "M9=1"):
        args += ["--set", reg]
    pokes = {CTX + o: w for o, w in context_words(unit, ratio_k).items()}
    pokes |= {SENDS + i: 0 for i in range(8)} | {SHAPER + i: 0 for i in range(4)}
    for address, word in pokes.items():
        args += ["--poke", f"{address:#x}={word:#x}"]
    for call, x in enumerate(inputs):
        for i, v in enumerate(x):
            args += ["--poke", f"{call}:{FRAMES + i:#x}={bits(v):#x}"]
        if name == "organ":
            # no circular buffering in the harness, so the write pointer is rewound each call
            args += ["--poke", f"{call}:{CTX + 27:#x}={ORGAN_LINE:#x}"]
    args += ["--calls", str(len(inputs)), "--dump", f"{CTX + 7:#x}:7"]
    for block in line_addresses(name):
        args += ["--dump", f"{block[0]:#x}:2"]
    return args


def parse_calls(out: str) -> list[dict[int, int]]:
    """`{address: word}` of every call in the output of `sharc-fx`."""
    calls: list[dict[int, int]] = []
    for line in out.splitlines():
        parts = line.split()
        if parts[:1] == ["call"]:
            calls.append({})
        elif parts[:1] == ["dump"] and calls:
            calls[-1][int(parts[1], 16)] = int(parts[2], 16)
    return calls


def compare(
    name: str,
    oracle: list[dict[int, int]],
    inputs: list[list[float]],
    ratio_k: float = SMOOTHING,
    blocks: int | None = None,
) -> dict[str, float]:
    """Worst error over all calls of the model against the oracle: relative error of the ratio and
    meters, largest step of a packed lane, and the range the ratio took. `blocks` overrides the
    unit's block count to show that the comparison tells them apart."""
    model = Model(blocks or UNITS[name].blocks, ratio_k)
    worst = {"state": 0.0, "lane": 0, "ratio_min": math.inf, "ratio_max": -math.inf}
    for got, x in zip(oracle, inputs, strict=True):
        line = model.call(x)
        have = [value(got[CTX + o]) for o in STATE_OFFSETS]
        want = [*model.sends_meter, *model.fed_meter, *model.ratio]
        for h, w in zip(have, want, strict=True):
            # `max` would drop a NaN error, so a word that is not finite counts as infinite
            error = abs(h - w) / max(abs(w), 1e-3) if math.isfinite(h) else math.inf
            worst["state"] = max(worst["state"], error)
        for addresses, words in zip(line_addresses(name), line, strict=False):
            for address, lanes in zip(addresses, words, strict=True):
                have_lanes = (got[address] & 0xFFFF, got[address] >> 16)
                gap = max(abs(h - w) for h, w in zip(have_lanes, lanes, strict=True))
                worst["lane"] = max(worst["lane"], gap)
        worst["ratio_min"] = min(worst["ratio_min"], model.ratio[0])
        worst["ratio_max"] = max(worst["ratio_max"], model.ratio[0])
    return worst


def agrees(worst: dict[str, float]) -> bool:
    # the DSP's own words drift by about 1e-4 over thousands of blocks of pure decay
    return worst["state"] < 5e-4 and worst["lane"] <= 1


def run_oracle(
    sharc_fx: Path, image: Path, args: list[str]
) -> list[dict[int, int]]:  # pragma: no cover - needs the image and oracle
    with tempfile.TemporaryDirectory() as tmp:
        file = Path(tmp) / "args"
        file.write_text("\n".join(args))
        run = subprocess.run(
            [str(sharc_fx), str(image), f"@{file}"], capture_output=True, text=True, check=True
        )
    return parse_calls(run.stdout)


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - needs the image and oracle
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("unit", choices=UNITS)
    ap.add_argument("image", type=Path)
    ap.add_argument("--sharc-fx", type=Path, default=Path("target/release/sharc-fx"))
    ap.add_argument("--calls", type=int, default=3000)
    ap.add_argument("--seed", type=int, default=1)
    ns = ap.parse_args(argv)
    blocks = UNITS[ns.unit].blocks
    inputs = signal(ns.calls, blocks, ns.seed)
    ok = True
    # the image's smoothing word, then a fast one that drives the ratio into both clamps
    for ratio_k in (SMOOTHING, f32(0.9)):
        oracle = run_oracle(ns.sharc_fx, ns.image, oracle_args(ns.unit, inputs, ratio_k))
        worst = compare(ns.unit, oracle, inputs, ratio_k)
        other = (
            compare(ns.unit, oracle, inputs, ratio_k, blocks=3 - blocks) if blocks == 2 else None
        )
        ok &= agrees(worst)
        print(
            f"{ns.unit}, k {ratio_k:.6f}, {ns.calls} calls: ratio and meters {worst['state']:.2e} "
            f"relative, line lanes {worst['lane']} steps, ratio {worst['ratio_min']:.4f} to "
            f"{worst['ratio_max']:.4f}"
        )
        if other:
            ok &= not agrees(other)
            print(f"  as one block a call: {other['state']:.2e} relative, {other['lane']} steps")
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())

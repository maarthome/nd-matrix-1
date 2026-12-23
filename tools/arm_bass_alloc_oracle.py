#!/usr/bin/env python3
"""Compare the B3 Bass allocator model with the ARM's note-on and note-off, write for write.

On the booted ARM harness (`arm_bass_real_capture.py`) sends random or fixed sequences of MIDI
keys and checks every PNO write and the 20 voice records against `organ_bass_alloc.Bass`. The
periodic tonewheel leakage routine `0xC00BD9E0` is patched to return at once: it is not part of
the key routines.

    uv run --with unicorn --with capstone python tools/arm_bass_alloc_oracle.py \
        target/fw_unpacked/bank0_CODE.bin target/fw_unpacked/bank0_SRAM.bin KEYDOWN.snap --seeds 1 2
    ... --golden     # the fixed script of the Rust test: event ticks and the FNV of the writes
    ... --drawbars   # held keys, then the real 16' / 8' drawbar edits: the 126 words of a rewrite

The addresses are OS v1.66. The snapshot path is a local cache of the booted harness (created
when missing, never committed). Research: `docs/research/organ-bass-allocator.md` s4.
"""

from __future__ import annotations

import argparse
import copy
import random
import struct
import sys
from collections.abc import Sequence
from pathlib import Path

import organ_bass_alloc as oa

LEAKAGE = 0xC00BD9E0
BX_LR = 0xE12FFF1E
TICK_WORD = 0x80001DC0
POOL_WORD = 0xC0599950 + 0x38
# the firmware's idle burst, not caused by keys
IDLE_WORDS = (0xB2F25, 0xB2F26, 0xB2FA1)
GAPS = (10, 11, 20, 40, 60, 120, 300)
HELD_MAX = 5
FNV_OFFSET, FNV_PRIME = 0xCBF29CE484222325, 0x100000001B3

# The script of the Rust golden: `(down, key, ticks of the harness to run after it)`. It chains
# releases of voices that have not started, reuse of own voices and stealing (four keys held).
SCRIPT: tuple[tuple[bool, int, int], ...] = (
    (True, 36, 40),
    (True, 48, 20),
    (True, 60, 10),
    (False, 48, 11),
    (True, 48, 120),
    (True, 64, 10),
    (True, 67, 10),
    (False, 36, 40),
    (True, 72, 300),
    (False, 72, 10),
    (True, 72, 10),
    (False, 72, 10),
    (False, 60, 60),
    (False, 48, 20),
    (False, 64, 20),
    (False, 67, 300),
    (True, 24, 40),
    (True, 108, 40),
    (False, 24, 120),
    (False, 108, 120),
)


def fnv1a(data: bytes) -> int:
    h = FNV_OFFSET
    for byte in data:
        h = ((h ^ byte) * FNV_PRIME) & 0xFFFFFFFFFFFFFFFF
    return h


def stream_hash(writes: Sequence[tuple[int, int]]) -> int:
    """FNV-1a of the `(address, word)` writes, both little endian 32 bit."""
    return fnv1a(b"".join(struct.pack("<II", a, w) for a, w in writes))


def script(seed: int, length: int, span: tuple[int, int]) -> list[tuple[bool, int, int]]:
    """Random `(down, key, gap)` events with at most `HELD_MAX + 1` keys held."""
    rng = random.Random(seed)
    held: list[int] = []
    out: list[tuple[bool, int, int]] = []
    while len(out) < length:
        if held and (len(held) > HELD_MAX or rng.random() < 0.45):
            down, key = False, held.pop(rng.randrange(len(held)))
        else:
            down, key = True, rng.randint(*span)
            if key in held:
                continue
            held.append(key)
        out.append((down, key, rng.choice(GAPS)))
    return out


def model_state(model: oa.Bass) -> list[tuple]:
    return [(v.owner, v.alloc, v.start, v.end, v.releasing, v.live) for v in model.voices]


class Arm:  # pragma: no cover - needs the firmware
    """The Bass object of the booted harness, held keys kept between events."""

    def __init__(self, code: Path, sram: Path, cache: Path) -> None:
        import arm_bass_real_capture as rc

        self.capture = rc.Capture(code, sram, cache)
        self.emu = self.capture.bass.emu

    def reset(self, pair: tuple[int, int]) -> None:
        self.capture.arm(pair)
        setup = self.capture.bass.h.setup
        setup.freeze()
        setup.reset()
        self.emu.uc.mem_write(LEAKAGE, struct.pack("<I", BX_LR))
        self.emu.uc.ctl_remove_cache(LEAKAGE, LEAKAGE + 0x250)

    def word(self, address: int) -> int:
        return self.emu.read32(address)

    def byte(self, address: int) -> int:
        return self.emu.uc.mem_read(address, 1)[0]

    def voices(self) -> list[tuple]:
        """The 20 voice records in the form of `model_state`."""
        array = self.word(self.word(POOL_WORD))
        out = []
        for i in range(20):
            v = self.word(array + 4 * i)
            alloc, start, end = (self.word(v + o) for o in (8, 0x10, 0x18))
            if alloc == 0 and start == 0:
                out.append((None, 0, 0, 0, False, False))
                continue
            owner = (0 if self.word(v + 0x28) == 2 else 1, self.word(v + 0x34), self.word(v + 0x38))
            out.append((owner, alloc, start, end, self.word(v + 4) == 1, self.byte(v + 0x30) != 0))
        return out

    def send(self, down: bool, key: int, gap: int) -> list[tuple[int, int]]:
        import arm_keydown as kd

        self.capture.bass.h.setup.rig.send(kd.note_on(key, 100) if down else kd.note_off(key))
        return self.drain(gap)

    def drain(self, ticks: int) -> list[tuple[int, int]]:
        """The PNO writes of the next `ticks`."""
        return [
            (m.dm_word, m.word2)
            for _t, m in self.capture.bass.h.setup.rig.tick(ticks)
            if m.chip == "PNO" and m.dm_word not in IDLE_WORDS
        ]


def event_tick(before: list[tuple], after: list[tuple], guess: int, model, down, key) -> int:
    """Tick the ARM processed an event at: the allocation time of a voice it took, else the first
    of the next ticks at which the model reaches the same records."""
    taken = [a[1] for a, b in zip(after, before, strict=True) if a[1] != b[1]]
    if taken:
        return taken[0]
    for tick in range(guess + 1, guess + 8):
        trial = copy.deepcopy(model)
        (trial.key_on if down else trial.key_off)(key, tick)
        if model_state(trial) == after:
            return tick
    return guess + 1


def run(arm: Arm, tables, keys, levels, events, pair) -> tuple[list, list]:  # pragma: no cover
    """Replay `events` on ARM and model; returns ARM ticks and writes, raises on a difference."""
    arm.reset(pair)
    model = oa.Bass(tables, keys, levels(*pair))
    ticks, stream = [], []
    for step, (down, key, gap) in enumerate(events):
        guess, before = arm.word(TICK_WORD), arm.voices()
        got = arm.send(down, key, gap)
        after = arm.voices()
        tick = event_tick(before, after, guess, model, down, key)
        want = (model.key_on if down else model.key_off)(key, tick)
        if want != got or model_state(model) != after:
            first = next((i for i, (g, w) in enumerate(zip(got, want)) if g != w), None)
            raise SystemExit(
                f"difference at event {step} ({'on' if down else 'off'} {key}): "
                f"{len(got)} ARM writes, {len(want)} model writes, first differing {first}"
            )
        ticks.append(tick)
        stream += got
    return ticks, stream


# `(16', 8')` positions of the drawbar check, each set by the two real edits.
DRAWBAR_STEPS = ((5, 3), (0, 8), (8, 8))
EDITS = (0x16D, 0x16E)
REWRITE_WORDS = sum(oa.WINDOW_WORDS) + 2


def run_drawbars(arm: Arm, tables, keys, levels) -> int:  # pragma: no cover
    """Holds three keys, edits the drawbars and compares each rewrite with the model."""
    arm.reset((8, 8))
    model = oa.Bass(tables, keys, levels(8, 8))

    def key(down: bool, k: int) -> None:
        guess, before = arm.word(TICK_WORD), arm.voices()
        got = arm.send(down, k, 120)
        tick = event_tick(before, arm.voices(), guess, model, down, k)
        if (model.key_on if down else model.key_off)(k, tick) != got:
            raise SystemExit(f"difference at key {'on' if down else 'off'} {k}")

    for k in (36, 48, 67):
        key(True, k)
    for pair in DRAWBAR_STEPS:
        got: list[tuple[int, int]] = []
        for edit, value in zip(EDITS, pair, strict=True):
            arm.capture.bass.edit(edit, value)
            got += arm.drain(1500)
        if arm.capture.bass.levels() != levels(*pair):
            raise SystemExit(f"the ARM did not reach the levels of {pair}")
        if got[-REWRITE_WORDS:] != model.set_levels(levels(*pair)):
            raise SystemExit(f"difference in the rewrite for drawbars {pair}")
        key(False, 48)
        key(True, 48)
    return len(DRAWBAR_STEPS)


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    p.add_argument("code", type=Path)
    p.add_argument("sram", type=Path)
    p.add_argument("cache", type=Path)
    p.add_argument("--seeds", type=int, nargs="*", default=[])
    p.add_argument("--events", type=int, default=220)
    p.add_argument("--low", type=int, default=24)
    p.add_argument("--high", type=int, default=108)
    p.add_argument("--sixteen", type=int, default=8)
    p.add_argument("--eight", type=int, default=8)
    p.add_argument("--golden", action="store_true")
    p.add_argument("--drawbars", action="store_true")
    return p


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - thin CLI
    a = build_parser().parse_args(argv)
    data = Path(__file__).resolve().parent.parent / "docs" / "research" / "data"
    tables = oa.Tables.read(a.code.read_bytes())
    keys = oa.read_keys(data / "bass-real-keys.csv", data / "bass-real-levels.csv")
    levels = oa.level_table(data / "bass-real-levels.csv")
    arm = Arm(a.code, a.sram, a.cache)
    pair = (a.sixteen, a.eight)
    for seed in a.seeds:
        events = script(seed, a.events, (a.low, a.high))
        _ticks, stream = run(arm, tables, keys, levels, events, pair)
        print(f"seed {seed} drawbars {pair}: {len(events)} events, {len(stream)} writes equal")
    if a.drawbars:
        print(f"{run_drawbars(arm, tables, keys, levels)} drawbar rewrites under held keys equal")
    if a.golden:
        ticks, stream = run(arm, tables, keys, levels, SCRIPT, (8, 8))
        print(f"golden: {len(stream)} writes, fnv1a64 {stream_hash(stream):#018x}")
        print(f"ticks after the first event: {[t - ticks[0] for t in ticks]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""The writer of the Vox key flags and row gain words, and the row weight law it computes.

`verify` boots the `arm_zone_capture` rig with the Vox model, watches the ARM stores into the
flag table and the row words while keys go down and up, and compares flags, row words and row
weights with `predict` for chords that include two keys folding onto one `(row, slot)`.

    python tools/arm_vox_flags.py verify target/fw_unpacked/bank0_CODE.bin \\
        target/fw_unpacked/bank0_SRAM.bin --cache target/keydown.snap

Result: `docs/research/pno-full-pass.md` section 8. Needs `unicorn` and the unpacked OS v1.66.
"""

from __future__ import annotations

import argparse
import sys
from dataclasses import dataclass
from pathlib import Path

from arm_vox_queue import ROWS, SLOT_OFFSETS, row_of

# VERIFIED (run of `verify`, v1.66): offsets in the Vox engine object.
FLAG_OFFSET, FLAG_STRIDE, SLOTS = 0x294, 0x14, 20
COUNT_OFFSET, SUM_OFFSET, ROW_WORDS_STRIDE = 0xA14, 0xA18, 8
LEVEL_OFFSET, LEVEL_STRIDE = 0xD18, 8
KEY_GAIN_OFFSET, WEIGHT_CACHE_OFFSET = 0x94, 0x60A0
# VERIFIED (listing and run): the stores of the key handler `0xC0225D78` (key-down) and of the
# release routine `0xC0225AC8` (key-up).
DOWN_STORES = {"flag": 0xC0225E2C, "sum": 0xC0225E4C, "count": 0xC0225E50}
UP_STORES = {"count": 0xC0225BD8, "sum": 0xC0225BDC, "flag": 0xC0225C08}
WEIGHT_MAX = 0x7FFFFF
ONE = 1 << 23


@dataclass
class State:
    """Flag counters, row key counts, row gain sums and row weights after some key events."""

    flags: dict[tuple[int, int], int]
    counts: dict[int, int]
    sums: dict[int, int]
    weights: dict[int, int]


def row_weight(levels: list[int], lit: list[int], count: int, total: int) -> int:
    """Weight of a row: the levels of its lit slots (once each) times the mean key gain (Q23)."""
    level = sum(levels[s] for s in lit)
    if count:
        level = (level * (total // count)) >> 23
    return min(level, WEIGHT_MAX)


def predict(held: list[int], levels: list[int], gains: dict[int, int] | None = None) -> State:
    """State with the notes `held`; `gains` maps a note to its Q23 key gain (default 1.0)."""
    flags: dict[tuple[int, int], int] = {}
    counts: dict[int, int] = {}
    sums: dict[int, int] = {}
    for note in held:
        for slot in range(len(SLOT_OFFSETS)):
            row = row_of(note, slot)
            flags[row, slot] = flags.get((row, slot), 0) + 1
            counts[row] = counts.get(row, 0) + 1
            sums[row] = sums.get(row, 0) + (gains or {}).get(note, ONE)
    weights = {
        row: row_weight(levels, [s for r, s in flags if r == row], counts[row], sums[row])
        for row in counts
    }
    return State(flags, counts, sums, weights)


def observed(read_bytes, read32, engine: int) -> State:  # noqa: ANN001
    """The same state read back from the engine object."""
    raw = read_bytes(engine + FLAG_OFFSET, ROWS * FLAG_STRIDE)
    flags = {
        (r, s): raw[r * FLAG_STRIDE + s]
        for r in range(ROWS)
        for s in range(SLOTS)
        if raw[r * FLAG_STRIDE + s]
    }
    counts, sums, weights = {}, {}, {}
    for row in range(ROWS):
        count = read32(engine + COUNT_OFFSET + ROW_WORDS_STRIDE * row)
        if count:
            counts[row] = count
            sums[row] = read32(engine + SUM_OFFSET + ROW_WORDS_STRIDE * row)
        weight = read32(engine + WEIGHT_CACHE_OFFSET + 4 * row)
        if weight:
            weights[row] = weight
    return State(flags, counts, sums, weights)


def diff(got: State, want: State) -> list[str]:
    """Names of the parts that differ (zero weights are ignored on both sides)."""
    bad = [n for n in ("flags", "counts", "sums") if getattr(got, n) != getattr(want, n)]
    if got.weights != {r: w for r, w in want.weights.items() if w}:
        bad.append("weights")
    return bad


#: Note sequences `(pressed in order, released after the presses)`. 72 and 84 fold onto row 84
#: for slot 19; 24 and 36 fold onto row 0 for slot 0.
CASES: list[tuple[list[int], list[int]]] = [
    ([60], []),
    ([60], [60]),
    ([60, 64, 67], []),
    ([72, 84], []),
    ([72, 84], [72]),
    ([72, 84], [72, 84]),
    ([24, 36], []),
]


def verify(code: Path, sram: Path, cache: Path | None) -> int:  # pragma: no cover - needs firmware
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import arm_keydown as kd
    import arm_zone_capture as zc

    setup = zc.prepare(code, sram, cache)
    setup.fresh()
    setup.keep({0})
    zc.install_organ_model(setup, 1, 0)
    setup.freeze()
    engine = zc.find_engine(setup)
    emu = setup.emu
    levels = [1 << (j % 20) for j in range(SLOTS)]
    spans = {
        "flag": (engine + FLAG_OFFSET, ROWS * FLAG_STRIDE),
        "row": (engine + COUNT_OFFSET, ROWS * ROW_WORDS_STRIDE),
    }
    stores: set[tuple[str, str, int]] = set()
    phase = ["down"]

    def hook(uc, _access, address, _size, _value, _user) -> None:  # noqa: ANN001
        pc = uc.reg_read(emu._u.arm_const.UC_ARM_REG_PC)
        for name, (base, size) in spans.items():
            if base <= address < base + size:
                if name == "row":
                    name = "count" if (address - base) % 8 == 0 else "sum"
                stores.add((phase[0], name, pc))

    for base, size in spans.values():
        emu.uc.hook_add(emu._u.UC_HOOK_MEM_WRITE, hook, begin=base, end=base + size - 1)
    bad = 0
    for pressed, released in CASES:
        setup.reset()
        for j, level in enumerate(levels):
            emu.write32(engine + LEVEL_OFFSET + LEVEL_STRIDE * j, level)
        held = list(pressed)
        phase[0] = "down"
        for note in pressed:
            setup.rig.send(kd.note_on(note, 100))
            setup.rig.tick(60)
        phase[0] = "up"
        for note in released:
            held.remove(note)
            setup.rig.send(kd.note_off(note))
            setup.rig.tick(60)
        wrong = diff(observed(emu.read_bytes, emu.read32, engine), predict(held, levels))
        print(f"press {pressed} release {released}: {'match' if not wrong else wrong}")
        bad += bool(wrong)
    want = {("down", k, v) for k, v in DOWN_STORES.items()}
    want |= {("up", k, v) for k, v in UP_STORES.items()}
    print(
        "stores:", ", ".join(f"{p} {n} {pc:#x}" for p, n, pc in sorted(stores)) or "none observed"
    )
    bad += stores != want
    print(f"[this + 0xC] = {emu.read32(engine + 0xC):#x}")
    return int(bad != 0)


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - thin CLI
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("command", choices=["verify"])
    ap.add_argument("image", type=Path)
    ap.add_argument("sram", type=Path)
    ap.add_argument("--cache", type=Path)
    ns = ap.parse_args(argv)
    return verify(ns.image, ns.sram, ns.cache)


if __name__ == "__main__":
    sys.exit(main())

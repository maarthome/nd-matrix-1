#!/usr/bin/env python3
"""The synth sustain and sostenuto pedals on the settled ARM harness (OS v1.66).

Sends real MIDI bytes through the firmware parser and prints the DSP messages of each step, so a
held key shows as a key-off word (`0x08`) that only leaves at pedal up
(`docs/research/synth-sustped.md` s5).

    uv run --with unicorn --with capstone python tools/arm_zones.py \\
        target/fw_unpacked/bank0_CODE.bin target/fw_unpacked/bank0_SRAM.bin \\
        --cache target/keydown.snap
    uv run --with unicorn --with capstone python tools/arm_synth_sustain.py \\
        target/fw_unpacked/bank0_CODE.bin target/fw_unpacked/bank0_SRAM.bin \\
        --cache target/keydown.snap "half=on:60:100:30,cc:64:64:30,off:60:0:60,cc:64:0:60"

A SCRIPT is `name=step,step,...` with steps `on:NOTE:VEL:TICKS`, `off:NOTE:0:TICKS` and
`cc:NUM:VAL:TICKS` (1 tick = 41.67 us). `--sus A,B,C` sets `Edt_Syn_kSustainEnable` per synth layer,
`--layers A,B,C` the enabled layers. Only message addresses and words are printed, never firmware
bytes.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

#: `Edt_Syn_kSustainEnable`.
SUS_ID = 0xF8
#: The rotor words the harness repeats every tick.
IDLE_WORDS = (0xB2F25, 0xB2F26, 0xB2FA1)
MIDI_STATUS = {"on": 0x90, "off": 0x80, "cc": 0xB0}


def parse_script(text: str) -> tuple[str, list[tuple[str, int, int, int]]]:
    """`name=kind:a:b:ticks,...` as a name and its steps."""
    name, _, body = text.partition("=")
    steps = []
    for part in body.split(","):
        kind, a, b, ticks = part.split(":")
        if kind not in MIDI_STATUS:
            raise ValueError(f"unknown step kind {kind!r} in {text!r}")
        steps.append((kind, int(a), int(b), int(ticks)))
    return name, steps


def midi(kind: str, a: int, b: int) -> bytes:
    """The channel 1 message of a step; a note off carries velocity 0."""
    return bytes([MIDI_STATUS[kind], a, 0 if kind == "off" else b])


def triple(text: str) -> list[int]:
    values = [int(v) for v in text.split(",")]
    if len(values) != 3:
        raise ValueError(f"expected A,B,C, got {text!r}")
    return values


def rig_for(
    image: Path, sram: Path, cache: Path, layers: list[int], sus: list[int]
):  # pragma: no cover
    import arm_edit_capture as aec
    import arm_keydown as kd
    import arm_piano_keyup as pk
    import arm_zones as az

    rig = kd.build_rig(image, sram, cache)
    emu = rig.emu
    az.enable_sections(emu)
    bases = az.layer_bases(emu)
    stores = aec.find_stores(emu)
    for i in range(3):
        for store in [s for s in stores if s.layer == 4 + i]:
            aec.apply_value(emu, store.address, SUS_ID, sus[i], window=200_000)
    # after the edits: an edit handler recomputes the zone bytes
    for i in range(7):
        az.force_zone(emu, bases[i], i >= 4 and bool(layers[i - 4]))
    rig.tick(4)
    pk.install_spin_skip(emu, [])
    return rig


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - needs firmware
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("image", type=Path)
    ap.add_argument("sram", type=Path)
    ap.add_argument("script", nargs="+")
    ap.add_argument("--cache", type=Path, required=True)
    ap.add_argument("--sus", type=triple, default=[1, 1, 1])
    ap.add_argument("--layers", type=triple, default=[1, 0, 0])
    ns = ap.parse_args(argv)
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    for text in ns.script:
        name, steps = parse_script(text)
        rig = rig_for(ns.image, ns.sram, ns.cache, ns.layers, ns.sus)
        print(f"=== {name} sus={ns.sus} layers={ns.layers}")
        for i, (kind, a, b, ticks) in enumerate(steps):
            rig.send(midi(kind, a, b))
            msgs = [(t, m) for t, m in rig.tick(ticks) if m.dm_word not in IDLE_WORDS]
            print(f"step {i} {kind}:{a}:{b}: {len(msgs)} msgs")
            for t, m in msgs[:80]:
                print(f"    t+{t} {m.chip} core{m.core} dm={m.dm_word:#x} {m.word2:#010x}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

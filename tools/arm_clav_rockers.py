#!/usr/bin/env python3
"""Which Clav rocker is which `Edt_Pno_kEq` bit: press TIMBRE in the firmware, read LEDs and OLED.

The booted panel session of `tools/arm_screens.py` presses the TIMBRE key (`0x20,0,6`) and, after
each press, reads the LED frame buffers the SRAM refresh routine (`0x800015A8`) shows on the panel
and the strings the OLED widgets got. No piano is loaded, so the piano type the panel code derives
from the sound class (`0xC0180E18`: 0 acoustic, 1 class 4 = Clav) is forced by a hook on its two
exits. The acoustic run names the three LEDs (values 1, 2, 3 are `Soft`, `Mid`, `Bright`); the Clav
run then gives the LEDs of each value `0..=7`. Note: `docs/research/piano-timbre-gain.md` s9.

    uv run --with unicorn python tools/arm_screens.py boot target/fw_unpacked/bank0_CODE.bin \
        target/fw_unpacked/bank0_SRAM.bin --out target/oled/state.bin
    uv run --with unicorn python tools/arm_clav_rockers.py target/fw_unpacked/bank0_CODE.bin \
        target/fw_unpacked/bank0_SRAM.bin --state target/oled/state.bin \
        --out docs/research/data/clav-rocker-leds.json

OS v1.66 only. The pure helpers are tested without the firmware.
"""

from __future__ import annotations

import argparse
import json
import sys
from collections.abc import Sequence
from pathlib import Path

import arm_screens as sc

TIMBRE_KEY = (0x20, 0, 6)
# VERIFIED (disassembly of the LED refresh, SRAM `0x80001630..0x800016F4`): the four frame buffers
# in scan order (stored to `0x60000010`, `0x14`, `0x20`, `0x24`), eight columns each, active low.
LED_BUFFERS = (
    ("10", 0x8000C0C0, 4),
    ("14", 0x8000C0E0, 1),
    ("20", 0x8000C100, 4),
    ("24", 0x8000C120, 1),
)
COLUMNS = 8
# VERIFIED (disassembly `0xC0180F54`, `0xC0180FF4`): the two ways out of the piano type routine;
# `r4 + 0xC` holds the type, which selects the name list, the step count and the LEDs.
TYPE_EXITS = (0xC0180F54, 0xC0180FF4)
TYPE_ACOUSTIC, TYPE_CLAV = 0, 1
STEPS = {TYPE_ACOUSTIC: 4, TYPE_CLAV: 8}
# The names of the three LEDs: the acoustic values 1..=3, and the Clav rocker at the same LED.
ACOUSTIC_NAMES = ("Soft", "Mid", "Bright")
ROCKERS = ("soft", "treble", "brilliant")

Led = tuple[str, int, int]  # (buffer, column, bit)


def lit_leds(buffers: dict[str, bytes]) -> set[Led]:
    """LEDs that are on (a clear bit) in the four frame buffers."""
    out: set[Led] = set()
    for name, _, width in LED_BUFFERS:
        data = buffers[name]
        for i, byte in enumerate(data):
            for k in range(8):
                if not byte >> k & 1:
                    out.add((name, i // width, (i % width) * 8 + k))
    return out


def changing(frames: Sequence[set[Led]]) -> list[set[Led]]:
    """Each frame without the LEDs that are on in every frame."""
    common = set.intersection(*frames)
    return [f - common for f in frames]


def timbre_leds(acoustic: dict[int, set[Led]]) -> list[Led]:
    """The three LEDs of values 1, 2, 3 on an acoustic piano (`Soft`, `Mid`, `Bright`)."""
    if acoustic[0] or any(len(acoustic[v]) != 1 for v in (1, 2, 3)):
        raise ValueError(f"not one LED per acoustic value: {acoustic}")
    leds = [next(iter(acoustic[v])) for v in (1, 2, 3)]
    if len(set(leds)) != 3:
        raise ValueError(f"acoustic values share a LED: {leds}")
    return leds


def rockers_of(lit: set[Led], leds: Sequence[Led]) -> list[str]:
    """Clav rocker names of the lit LEDs, in panel order."""
    if not lit <= set(leds):
        raise ValueError(f"a LED outside the TIMBRE group changed: {sorted(lit - set(leds))}")
    return [name for name, led in zip(ROCKERS, leds, strict=True) if led in lit]


def run_type(code: Path, sram: Path, state: Path, piano_type: int):  # noqa: ANN201  # pragma: no cover
    """Press TIMBRE through every value: `{value: lit LEDs}` and `{value: OLED strings}`."""
    session = sc.Session(code, sram)
    session.load_state(state.read_bytes())
    emu = session.emu

    def force(_uc, _address, _size, _user) -> None:  # noqa: ANN001
        emu.write32(emu.reg(4) + 0xC, piano_type)

    for address in TYPE_EXITS:
        emu.uc.hook_add(emu._u.UC_HOOK_CODE, force, begin=address, end=address)  # noqa: SLF001

    def leds() -> set[Led]:
        lit: set[Led] = set()
        for _ in range(3):  # several times: the panel may blink a LED
            session.run(7)
            lit |= lit_leds({n: emu.read_bytes(a, COLUMNS * width) for n, a, width in LED_BUFFERS})
        return lit

    steps = STEPS[piano_type]
    frames, texts = [leds()], {}
    for press in range(1, steps + 1):
        first = len(session.texts)  # the pop-up may redraw after the press returns
        session.press([TIMBRE_KEY])
        frames.append(leds())
        drawn = dict.fromkeys(t.text for t in session.texts[first:] if t.text != "Equalizer")
        texts[press % steps] = list(drawn)
    changed = changing(frames)
    return {press % steps: lit for press, lit in enumerate(changed)}, texts


def report(acoustic: dict[int, set[Led]], clav: dict[int, set[Led]], texts: dict) -> dict:
    """The committed JSON: the LED of each name and the rockers and OLED text of each Clav value."""
    leds = timbre_leds(acoustic)
    return {
        "os": "1.66",
        "leds": {name: list(led) for name, led in zip(ACOUSTIC_NAMES, leds, strict=True)},
        "clav": [
            {"keq": v, "rockers": rockers_of(clav[v], leds), "oled": texts.get(v, [])}
            for v in range(STEPS[TYPE_CLAV])
        ],
    }


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - needs the local firmware
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("image", type=Path)
    ap.add_argument("sram", type=Path)
    ap.add_argument("--state", type=Path, required=True)
    ap.add_argument("--out", type=Path, required=True)
    ns = ap.parse_args(argv)
    acoustic, _ = run_type(ns.image, ns.sram, ns.state, TYPE_ACOUSTIC)
    clav, texts = run_type(ns.image, ns.sram, ns.state, TYPE_CLAV)
    data = report(acoustic, clav, texts)
    ns.out.write_text(json.dumps(data, indent=1) + "\n", encoding="utf-8")
    for row in data["clav"]:
        print(row)
    return 0


if __name__ == "__main__":
    sys.exit(main())

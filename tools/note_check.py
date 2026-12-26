#!/usr/bin/env python3
"""Score ``audio_notes.py`` on emulator renders of known MIDI (bean ``ns4-rh3z``).

Writes a synthetic B3 program (no bank, firmware or video), renders a fixed note sequence with
``ns4 render-patch --events``, transcribes the WAV and compares it with the sequence.

    cargo build --release -p nord-core --bin ns4
    python tools/note_check.py --ns4 target/release/ns4 --out target/note_check
"""

from __future__ import annotations

import argparse
import json
import struct
import subprocess
import sys
from pathlib import Path
from typing import Any

import audio_notes
import ns4_inspect
import numpy as np
from video_ref import read_wav_stereo

SR = 48_000
# Drawbars 16', 5 1/3', 8', 4', 2 2/3', 2', 1 3/5', 1 1/3', 1'.
REGISTRATIONS = {
    "flute8": [0, 0, 8, 0, 0, 0, 0, 0, 0],  # one partial at the played pitch
    "8_4_2": [0, 0, 8, 8, 0, 8, 0, 0, 0],  # octave partials above it
    "888": [8, 8, 8, 0, 0, 0, 0, 0, 0],  # 16' sounds an octave under the key
}
# Chords (MIDI notes held together), one after another.
SEQUENCE = (
    (36,),
    (48,),
    (60,),
    (64,),
    (67,),
    (72,),
    (84,),
    (96,),
    (60, 64, 67),
    (53, 57, 60),
    (48, 67, 76),
    (62, 65, 69, 72),
)
NOTE_S = 0.6
GAP_S = 0.4


def reference_events() -> list[dict[str, Any]]:
    events = []
    for i, chord in enumerate(SEQUENCE):
        onset = round(0.1 + i * (NOTE_S + GAP_S), 3)
        for midi in chord:
            events.append({"midi": midi, "onset_s": onset, "offset_s": round(onset + NOTE_S, 3)})
    return events


def blank_program() -> bytes:
    """A ``.ns4p`` of the right size and schema; every field is then overwritten or disabled."""
    schema = ns4_inspect.EXPECTED_SCHEMAS["ns4p"]
    header = b"CBIN" + struct.pack("<I", 1) + b"ns4p"
    header += struct.pack("<HHIII", 0, 0, 0, schema, 0) + bytes(18) + struct.pack(">H", schema)
    return header + bytes(ns4_inspect.EXPECTED_SIZES["ns4p"] - len(header))


def organ_only(program: dict[str, Any], drawbars: list[int]) -> dict[str, Any]:
    """``program`` as one plain B3 layer: no split, transpose, effects, piano or synth."""
    program["global"].update(
        split_enabled=False,
        transpose_enabled=False,
        transpose=0,
        master_compressor=0.0,
        global_fx={"compressor": False, "delay": False, "reverb": False},
        # An all-zero payload enables no section and no key zone (silence). These values turn
        # the organ section on for the whole keyboard.
        section_enable_i=5,
        section_enable_ii=2,
        scene_1_mask=81,
        scene_2_mask=8,
        kb_zone=[10] * 7,
    )
    organ = program["organ"]
    organ.update(
        model="B3",
        percussion_on=False,
        vibrato_on=False,
        rotary_enabled=False,
        layer_a_enabled=True,
        layer_b_enabled=False,
        layer_a_octave=0,
        layer_a_level=1.0,
        drawbars_a=list(drawbars),
    )
    organ["fx"].update({k: False for k in organ["fx"] if k.endswith("_enabled")})
    for section in ("piano", "synth"):
        for key, layer in program[section].items():
            if key.startswith("layer_"):
                layer["enabled"] = False
    return program


def run_registration(ns4: Path, out: Path, name: str) -> dict[str, Any]:
    def call(*args: str) -> None:
        subprocess.run([str(ns4), *args], check=True, capture_output=True)

    out.mkdir(parents=True, exist_ok=True)
    blank, blank_json = out / "blank.ns4p", out / "blank.json"
    patch_json, patch = out / f"{name}.json", out / f"{name}.ns4p"
    events, wav = out / "events.json", out / f"{name}.wav"
    blank.write_bytes(blank_program())
    call("convert", str(blank), "--to-json", str(blank_json))
    program = organ_only(json.loads(blank_json.read_text()), REGISTRATIONS[name])
    patch_json.write_text(json.dumps(program))
    call("convert", str(patch_json), "--to-ns4p", str(patch), "--template", str(blank))
    reference = reference_events()
    events.write_text(json.dumps({"events": reference}))
    frames = int((reference[-1]["offset_s"] + GAP_S) * SR)
    call(
        "render-patch", str(patch), "--events", str(events), "--frames", str(frames),
        "--wav", str(wav),
    )  # fmt: skip
    sr, left, right = read_wav_stereo(wav)
    mono = 0.5 * (np.asarray(left) + np.asarray(right))
    return audio_notes.score_events(reference, audio_notes.transcribe(mono, sr))


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--ns4", type=Path, default=Path("target/release/ns4"))
    parser.add_argument("--out", type=Path, default=Path("target/note_check"))
    args = parser.parse_args(argv)
    results = {name: run_registration(args.ns4, args.out, name) for name in REGISTRATIONS}
    print(json.dumps(results, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())

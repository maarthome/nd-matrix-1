#!/usr/bin/env python3
"""How many factory programs have a delay on, per unit kind, mode and time morph.

Reads the programs of a `.ns4b` archive through `ns4 inspect --json`. An FX block counts when its
layer is on in Scene I and it has the delay on; Analog is bit 1 of `delay_mode`; a "morph" is a
non zero `delay_rate_morph` on a Digital delay.

    cargo build --release -p nord-core --bin ns4
    python tools/fx_delay_census.py "<backup>.ns4b" --ns4 target/release/ns4

Only counts are printed (D20). Used by `docs/research/fx-delay-fade.md` and `fx-delay-pru.md`.
"""

from __future__ import annotations

import argparse
import sys
import zipfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from arm_program_amp_mid import decode  # noqa: E402

GROUPS = {"organ": ("organ",), "piano or synth": ("piano", "synth")}


def layer_on(section: dict, letter: str) -> bool:
    """Whether layer `letter` is on in Scene I, the scene a program loads into (organ sections hold
    `layer_a_enabled`, piano and synth `layer_a.enabled`)."""
    layer = section.get(f"layer_{letter}")
    if isinstance(layer, dict):
        return bool(layer.get("enabled"))
    return bool(section.get(f"layer_{letter}_enabled"))


def fx_blocks(section: dict) -> list[dict]:
    """The FX blocks of the layers that are on: `fx_a`/`fx_b`/`fx_c` follow their layer, the
    organ's shared `fx` any of its layers."""
    out = [section[f"fx_{x}"] for x in "abc" if f"fx_{x}" in section and layer_on(section, x)]
    if "fx" in section and any(layer_on(section, x) for x in "ab"):
        out.append(section["fx"])
    return out


def delays(program: dict, sections: tuple[str, ...]) -> list[dict]:
    """The FX blocks with the delay on, in layers that are on."""
    return [
        block
        for name in sections
        for block in fx_blocks(program.get(name, {}))
        if block.get("delay_enabled")
    ]


def is_analog(block: dict) -> bool:
    return bool(block["delay_mode"] >> 1 & 1)


def census(programs: list[dict], sections: tuple[str, ...]) -> dict[str, int]:
    """Programs with a delay on, with an Analog one, with a Digital one, with a Digital morph."""
    out = {"on": 0, "analog": 0, "digital": 0, "digital_time_morph": 0}
    for program in programs:
        blocks = delays(program, sections)
        if not blocks:
            continue
        digital = [b for b in blocks if not is_analog(b)]
        out["on"] += 1
        out["analog"] += len(digital) < len(blocks)
        out["digital"] += bool(digital)
        out["digital_time_morph"] += any(any(b["delay_rate_morph"].values()) for b in digital)
    return out


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - needs the local backup
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("ns4b", type=Path)
    ap.add_argument("--ns4", type=Path, default=Path("target/release/ns4"))
    args = ap.parse_args(argv)
    with zipfile.ZipFile(args.ns4b) as archive:
        blobs = [archive.read(n) for n in archive.namelist() if n.endswith(".ns4p")]
    with ThreadPoolExecutor(4) as pool:
        programs = list(pool.map(lambda b: decode(args.ns4, b), blobs))
    print(f"{len(programs)} programs")
    for name, sections in GROUPS.items():
        print(f"{name}: {census(programs, sections)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""Compare the eight FX chain defaults of the ARM `Edt_*` table with the booted firmware (ns4-3o4j).

The emulator boots the ARM with fake DSP ports **installed before the boot**, so every word the
firmware pushes while it builds its initial state is logged (no program is stored, so this is the
start state of an unprogrammed layer). Then, from the settled state, each default is written into
its value cell and dispatched through the FX unit (`fx_clients.py`). A dispatched word matches
when it equals the word the DSP already holds: the last boot message to that address, or, where the
boot sent none, the word of the DSP loader image.

`cell_is_default` says whether the unit's value cell, as the boot left it, already holds the
table default (the ARM side of the comparison).

Two cell encodings are tried: `q16` (`v << 16`, how the continuous handlers read a knob) and
`raw` (`v`, how the cell reads in the settled snapshot). The CSV holds counts only, never words.

    uv run --with unicorn --with capstone python tools/arm_fx_defaults.py \\
        target/fw_unpacked/bank0_CODE.bin target/fw_unpacked/bank0_SRAM.bin \\
        --csv docs/research/data/fx-defaults-lle.csv

Note: `docs/research/fx-defaults-lle.md`. Needs `unicorn` and the unpacked OS v1.66 firmware.
"""

from __future__ import annotations

import argparse
import csv
import io
import struct
import sys
from collections.abc import Callable, Iterable
from dataclasses import dataclass
from pathlib import Path

if __package__ in (None, ""):
    sys.path.insert(0, str(Path(__file__).resolve().parent))

#: The eight chain words of `fw_defaults_table.rs`: (chain field, edit id name).
PARAMS = (
    ("mod1_amount", "Edt_Effects_kFx1Amt"),
    ("mod2_amount", "Edt_Effects_kFx2Amt"),
    ("eq_mid_freq_hz", "Edt_Effects_kAmpMidFreq"),
    ("comp_amount", "Edt_Effects_kCmpAmt"),
    ("delay_time_ms", "Edt_Effects_kDlyRateClkDiv"),
    ("delay_mix", "Edt_Effects_kDlyMix"),
    ("delay_feedback", "Edt_Effects_kDlyFbkAmt"),
    ("reverb_mix", "Edt_Effects_kRvbAmt"),
)
CHIPS = ("FX", "PNO", "ORG")  # image index order, `ns4_dsp_images.NAMES`
FIELDS = [
    "field",
    "unit",
    "kind",
    "mode",
    "boot_same",
    "boot_differ",
    "image_same",
    "image_differ",
    "cell_is_default",
]
MODES = ("q16", "raw")

Key = tuple[str, int, int]  # (chip, core, dm word)


@dataclass(frozen=True)
class Tally:
    """How the words of one dispatch compare with what the DSP already holds."""

    boot_same: int = 0
    boot_differ: int = 0
    image_same: int = 0
    image_differ: int = 0


def last_words(messages: Iterable) -> dict[Key, int]:
    """`{(chip, core, dm_word): word}` of the last message to each address."""
    return {(m.chip, m.core, m.dm_word): m.word2 for m in messages}


def tally(sent: dict[Key, int], boot: dict[Key, int], image: Callable[[Key], int | None]) -> Tally:
    """Classify each dispatched word against the boot message, else the loader image."""
    counts = [0, 0, 0, 0]
    for key, word in sent.items():
        if key in boot:
            counts[0 if boot[key] == word else 1] += 1
        else:
            counts[2 if image(key) == word else 3] += 1
    return Tally(*counts)


def image_reader(images: dict[tuple[str, int], bytes]) -> Callable[[Key], int | None]:
    """Word `w` of a core's flat memory image is the four bytes at `4 w`; `None` outside it."""

    def read(key: Key) -> int | None:
        chip, core, word = key
        mem = images.get((chip, core))
        if mem is None or 4 * word + 4 > len(mem):
            return None
        return struct.unpack_from("<I", mem, 4 * word)[0]

    return read


def rows_csv(rows: list[dict]) -> str:
    out = io.StringIO()
    w = csv.DictWriter(out, FIELDS, lineterminator="\n")
    w.writeheader()
    w.writerows(rows)
    return out.getvalue()


def summarise(rows: list[dict]) -> dict[tuple[str, str], Tally]:
    """Sum the tallies of all units per `(field, mode)`."""
    out: dict[tuple[str, str], Tally] = {}
    for r in rows:
        key = (r["field"], r["mode"])
        t = out.get(key, Tally())
        out[key] = Tally(
            *(getattr(t, f) + int(r[f]) for f in FIELDS[4:8]),
        )
    return out


def load_images(code: bytes) -> dict[tuple[str, int], bytes]:
    """Flat memory image of every core of the FX, PNO and ORG loader streams in `bank0_CODE`."""
    import ns4_dsp_images as di
    import ns4_dsp_ldr as ldr

    out: dict[tuple[str, int], bytes] = {}
    for chip, (offset, length) in zip(CHIPS, di.find_chain(code), strict=False):
        img = code[offset : offset + length]
        blocks, _ = ldr.parse_blocks(img)
        for i, core in enumerate(ldr.split_cores(blocks), 1):
            out[(chip, i)] = bytes(ldr.sram_image(img, core))
    return out


def run(code: Path, sram: Path) -> list[dict]:  # pragma: no cover - needs unicorn and firmware
    import arm_boot_full as bf
    import arm_edit_capture as cap
    import arm_steady as ast
    import fx_clients as fc

    emu = bf.prepare(code, sram)
    emu.install_dsp_ports()
    pc, _n, err = ast.boot_to_main_loop(emu)
    if pc != ast.MAIN_LOOP:
        raise SystemExit(f"boot stopped at {pc:#x} {err}")
    boot_messages = list(emu.messages)
    emu.install_dsp_ports()
    ast.enable_real_timer(emu)
    for _ in range(20):
        emu.clear_messages()
        ast.run_ticking(emu, 20_000_000)
        if not emu.port_writes:
            break
        boot_messages += emu.messages
    boot = last_words(boot_messages)
    print(f"{len(boot_messages)} boot messages, {len(boot)} addresses", flush=True)
    blob = ast.snapshot(emu)
    params = {p.name: p for p in cap.load_params(Path("docs/research/arm-edit-params.csv"), ".")}
    with Path("docs/research/arm-edit-params.csv").open(encoding="utf-8") as fh:
        default = {r["name"]: int(r["default"]) for r in csv.DictReader(fh)}
    markers = {n: p.edit_id for n, p in params.items() if "SectionMode" in n or "LeslieEnable" in n}
    noise = cap.baseline_keys(emu)
    ast.restore(emu, blob)
    emu.install_dsp_ports()
    image = image_reader(load_images(code.read_bytes()))
    rows = []
    for unit in fc.find_units(emu, markers):
        for field, name in PARAMS:
            p = params[name]
            cell = cap.value_cell(emu, unit.address, p.edit_id)
            held = cell is not None and emu.read32(cell) == default[name]
            for mode in MODES:
                word = cap.cell_word(p, default[name], mode)
                result = cap.apply_value(emu, unit.address, p.edit_id, word)
                sent = last_words(
                    m
                    for m in cap.checked_messages(result, f"{name} unit {unit.index}")
                    if (m.chip, m.core, m.path, m.dm_word) not in noise
                )
                t = tally(sent, boot, image)
                rows.append(
                    {"field": field, "unit": unit.index, "kind": unit.kind, "mode": mode}
                    | vars(t)
                    | {"cell_is_default": int(held)}
                )
                ast.restore(emu, blob)
                emu.install_dsp_ports()
    return rows


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - thin CLI
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("image", type=Path)
    ap.add_argument("sram", type=Path)
    ap.add_argument("--csv", type=Path)
    ns = ap.parse_args(argv)
    rows = run(ns.image, ns.sram)
    if ns.csv:
        ns.csv.write_text(rows_csv(rows), encoding="utf-8")
    print(f"cells at the default: {sum(r['cell_is_default'] for r in rows)} of {len(rows)}")
    for (field, mode), t in summarise(rows).items():
        print(f"{field:16s} {mode:4s} {t}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

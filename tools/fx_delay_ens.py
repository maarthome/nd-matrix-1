#!/usr/bin/env python3
"""The delay feedback effect `ENS` (`kDlyFbFxType` 2 and 3) from the booted ARM, and its check.

The delay unit installs a second stage record after the delay, on the same buffer: routine
`0x1243EF` of FX core 1. It is the Mod 2 ensemble (`0x123A7B` of FX core 2) with its waveform
table at another address, and the ARM writes it the words of the Mod 2 `ENS` of the same unit at
a fixed rate and an amount that falls with `kDlyFbkAmt`.

`words` compares those words with the Mod 2 captures; `code` compares the two routines parcel by
parcel and their tables word by word; `wiring` shows that the stage processes the delay output. The
method and the numbers are in `docs/research/fx-delay-ens.md`.

    uv run --with unicorn python -I tools/fx_delay_ens.py words CODE SRAM --unit 0
    python tools/fx_delay_ens.py code
    uv run --with unicorn --with numpy python -I tools/fx_delay_ens.py wiring CODE SRAM
"""

from __future__ import annotations

import argparse
import math
import sys
from pathlib import Path

if __package__ in (None, ""):
    sys.path.insert(0, str(Path(__file__).resolve().parent))

import fx_model_mod2
from fx_delay_chorus import chorus_state, context
from fx_delay_rig import DLY_DRY, Edits, delay_edits, run_oracle

ROUTINE, MOD2_ROUTINE = 0x1243EF, 0x123A7B
LENGTH = 0x124562 - ROUTINE  # both entries: the routine and its ring clear
TABLE_PARCEL = 0x1243FC  # the low half of the table address
TABLE, MOD2_TABLE = 0xC0C74, fx_model_mod2.ENS_ADDR  # DM, core 1 and core 2
MOD2_TYPE = 8  # `kFx2Type` ENS: the words of both delay types are its words
# delay type -> (`kFx2Rate`, amount at `kDlyFbkAmt` 0, amount at 127)
VARIANTS = {2: (64, 32, 10), 3: (96, 60, 30)}


def amount(delay_type: int, feedback: int) -> int:
    """`kFx2Amt` of the delay ensemble at `kDlyFbkAmt` `feedback` (as `fw_delay_ens::amount`)."""
    _, hi, lo = VARIANTS[delay_type]
    return hi - math.ceil((hi - lo) * feedback / 127)


def state_of(words: dict[int, int]) -> int:
    """State pointer of the ensemble record among the written `{DM word: value}`."""
    state = chorus_state(words, (ROUTINE, MOD2_ROUTINE))
    if state is None:
        raise RuntimeError("no ensemble record")
    return state


def same_table(core1: bytes, core2: bytes) -> bool:
    """Whether the waveform table of each routine holds the same 1025 words."""
    return core1[4 * TABLE : 4 * (TABLE + 1025)] == core2[4 * MOD2_TABLE : 4 * (MOD2_TABLE + 1025)]


def words_report(rig, unit: int, values: list[int]) -> int:  # pragma: no cover - firmware
    failed = 0
    for delay_type, (rate, _, _) in VARIANTS.items():
        # One rig: each capture resets the unit, so take the Mod 2 words first.
        mod2 = Edits(rig, unit)
        for name, value in (("Type", MOD2_TYPE), ("Enable", 1), ("Rate", rate)):
            mod2.set("kFx2" + name, value)
        mod2_state = state_of(mod2.words)
        want: dict[int, dict[int, int]] = {}
        for v in sorted({amount(delay_type, fb) for fb in values}):
            mod2.set("kFx2Amt", v)
            want[v] = context(mod2.words, mod2_state)
        dly = delay_edits(rig, unit, delay_type)
        state = state_of(dly.words)
        total, bad = 0, 0
        for fb in values:
            dly.set("kDlyFbkAmt", fb)
            got, ref = context(dly.words, state), want[amount(delay_type, fb)]
            total += len(got)
            bad += sum(got.get(o) != ref.get(o) for o in got.keys() | ref.keys())
        dly.set("kDlyMix", 127)
        fixed = context(dly.words, state) == got
        failed += bad + (not fixed)
        print(
            f"unit {unit} type {delay_type}: {total} words at {len(values)} feedback values, "
            f"{bad} differ from Mod 2 type {MOD2_TYPE} at rate {rate}; "
            f"unchanged by mix: {fixed}"
        )
    return failed


def code_differences(core1: bytes, core2: bytes) -> list[int]:
    """Instruction addresses (of the delay routine) whose 16-bit parcel differs between the two
    routines, the ring clear entry included. A flat SRAM image holds a parcel `2 * pc` bytes in."""
    n = 2 * LENGTH
    a, b = (
        core1[2 * ROUTINE : 2 * ROUTINE + n],
        core2[2 * MOD2_ROUTINE : 2 * MOD2_ROUTINE + n],
    )
    return [ROUTINE + i // 2 for i in range(0, n, 2) if a[i : i + 2] != b[i : i + 2]]


def code_report(ns) -> int:  # pragma: no cover - needs both images
    core1, core2 = ns.image.read_bytes(), ns.image2.read_bytes()
    differ, table = code_differences(core1, core2), same_table(core1, core2)
    where = ", ".join(f"{pc:#x}" for pc in differ)
    print(f"{LENGTH} parcels, {len(differ)} differ at {where}; same table: {table}")
    return 0 if differ == [TABLE_PARCEL] and table else 1


def wiring_ok(peak: float, muted: float, changed: float) -> bool:
    """A dry note behind the delay record: heard (`peak`), silenced by the delay's dry gain 0
    (`muted`), and `changed` from the delay without a feedback effect, so the stage ran."""
    return peak > 0.0 and muted <= 1e-6 * peak and changed > 1e-3 * peak


def wiring_report(rig, ns) -> int:  # pragma: no cover - needs the booted firmware and the oracle
    """The stage processes the delay output: it changes the dry note, and the delay's dry gain 0
    silences it."""
    import fx_oracle_live as live
    import numpy as np

    sig = np.zeros((14_000, 2), np.float32)
    tone = 0.5 * np.sin(2 * np.pi * 1000 * np.arange(200) / live.FRAME_RATE)
    sig[12_000:12_200] = tone[:, None]
    failed = 0
    for delay_type in VARIANTS:
        outputs = []
        muted_gain = [(DLY_DRY, live.f32(0.0))]
        for effect, extra in ((delay_type, []), (0, []), (delay_type, muted_gain)):
            e = delay_edits(rig, 0, effect)
            e.set("kDlyMix", 64)
            words = live.null_chain() + [(live.MASTER, live.F_ONE)]
            words += sorted(e.words.items()) + extra
            outputs.append(run_oracle(ns, words, sig)[12_000:12_300])
        full, delay_only, muted = outputs
        peak, quiet = float(np.abs(full).max()), float(np.abs(muted).max())
        changed = float(np.abs(full - delay_only).max())
        print(
            f"type {delay_type}: peak {peak:.5f}, {changed:.5f} from the delay alone, "
            f"with the delay's dry gain 0 {quiet:.5f}"
        )
        failed += not wiring_ok(peak, quiet, changed)
    return failed


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - thin CLI
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("command", choices=("words", "code", "wiring"))
    ap.add_argument("code", type=Path, nargs="?")
    ap.add_argument("sram", type=Path, nargs="?")
    ap.add_argument("--cache", type=Path)
    ap.add_argument("--params", type=Path, default=Path("docs/research/arm-edit-params.csv"))
    ap.add_argument("--unit", type=int, default=0, choices=(0, 4))
    ap.add_argument("--values", type=int, nargs="*", default=list(range(128)))
    ap.add_argument("--image", type=Path, default=Path("target/sram/core1_sram.bin"))
    ap.add_argument("--image2", type=Path, default=Path("target/sram/core2_sram.bin"))
    ap.add_argument("--sharc", type=Path, default=Path("target/release/sharc-fxlive"))
    ns = ap.parse_args(argv)
    if ns.command == "code":
        return code_report(ns)
    if not ns.code or not ns.sram:
        ap.error("CODE and SRAM required")
    import fx_enable

    rig = fx_enable.Rig(ns.code, ns.sram, ns.cache, ns.params)
    if ns.command == "wiring":
        return 1 if wiring_report(rig, ns) else 0
    return 1 if words_report(rig, ns.unit, ns.values) else 0


if __name__ == "__main__":  # pragma: no cover
    raise SystemExit(main())

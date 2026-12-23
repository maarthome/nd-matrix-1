#!/usr/bin/env python3
"""Words of the Mod 2 variations that inherit their base type's (`kFx2Type` 3 `FLANG`, 7 `VIBE`).

`words` changes `kFx2Type` on the organ, piano and synth units of the booted firmware and checks
the words the DSP holds afterwards, from the image row under the boot messages plus the
messages of the ARM: entered from power on, from the base type and by way of another module.
`null` installs the port's stage in the SHARC oracle with those words and compares it with the
native port, with and without `FirmwareFx::mod2_variation_words`. Method and results:
`docs/research/fx-mod2-variations.md`.

    uv run --with unicorn python tools/fx_mod2_variation.py words CODE.bin SRAM.bin --cache SNAP
    python tools/fx_mod2_variation.py null target/sram/core1_sram.bin

`words` also reads the flat SRAM images (`ns4_dsp_ldr.py --sram`) and boot scripts
(`arm_bulk_tables.py capture`) of the FX and PNO chips. `null` needs
`cargo build --release -p nord-sharc --bin sharc-fxlive` and
`cargo build --release -p nord-tools --bin fx_live_install --bin fx_live_native`. Only derived
numbers are printed; no firmware or audio content.
"""

from __future__ import annotations

import argparse
import struct
import sys
import tempfile
from pathlib import Path
from typing import NamedTuple

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fx_mod_call_rate as mcr
import fx_oracle_live as live


class Variation(NamedTuple):
    """A variation type: the words that differ from what the port otherwise plays."""

    base: int
    #: a word every switch into the module writes, and its offset from `I1` (locates `I1`)
    anchor: tuple[int, int]
    #: offset from `I1` to the word the DSP holds on the variation
    words: dict[int, int]


VARIATIONS = {
    3: Variation(2, (-20, 0x96DA6), {-3: 0}),
    7: Variation(
        6,
        (3, 0x3FC9006A),
        {-8: 0x3F800000, -9: 0x3F800000, -12: 0, -13: 0, -18: 0, -19: 0, -20: 0, -21: 0},
    ),
}
UNITS = {3: "organ", 4: "piano", 0: "synth"}
#: unit kinds whose FX run on the PNO chip
ON_PNO = ("organ",)


def sequences(ty: int) -> tuple[tuple[int, ...], ...]:
    """Type sequences from power on that end on `ty`: direct, from the base, by way of `PHAS`."""
    base = VARIATIONS[ty].base
    return (ty,), (base, ty), (base, 0, ty)


def anchor(messages: list[tuple[int, int]], ty: int) -> int:
    """`I1` of the unit's Mod 2 context from the `(dm word, value)` messages of a switch."""
    offset, word = VARIATIONS[ty].anchor
    found = {a for a, w in messages if w == word}
    if len(found) != 1:
        raise ValueError(f"expected one anchor word, found {len(found)}")
    return found.pop() - offset


def script_words(text: str) -> dict[int, int]:
    """Last value of every DM word of a boot script (`CHIP ADDR WORD` lines)."""
    out = {}
    for line in text.splitlines():
        fields = line.split()
        if len(fields) == 3 and fields[1].startswith("0x"):
            out[int(fields[1], 0)] = int(fields[2], 0)
    return out


def power_on(image: bytes, boot: dict[int, int], address: int) -> int:
    """The word at DM `address` after the boot: the boot message, else the image."""
    return boot.get(address, struct.unpack_from("<I", image, 4 * address)[0])


def final_words(
    steps: list[list[tuple[int, int]]], i1: int, start: dict[int, int]
) -> dict[int, int]:
    """Last value at every offset of `start` (its power on value) after the messages of `steps`."""
    out = dict(start)
    for step in steps:
        out.update({a - i1: w for a, w in step if a - i1 in start})
    return out


def captured_steps(send, seq: list[int], noise: set, what: str) -> list[list[tuple[int, int]]]:
    """(address, word) pairs each value of `seq` sent; a faulting ARM call raises."""
    import arm_edit_capture as cap

    steps = []
    for value in seq:
        messages = cap.checked_messages(send(value), f"{what} value {value}")
        steps.append(
            [(m.dm_word, m.word2) for m in messages
             if (m.chip, m.core, m.path, m.dm_word) not in noise]
        )  # fmt: skip
    return steps


def cmd_words(args: argparse.Namespace) -> int:
    import arm_edit_capture as cap
    import arm_steady as ast
    import fx_clients as fc

    emu, blob = fc.fx_snapshot(args.code, args.sram, args.cache)
    names = {
        "Edt_OrgCom_kEffectsLeslieEnable",
        "Edt_PnoCom_kEffectsSectionModePno_private",
        "Edt_SynCom_kEffectsSectionModeSyn_private",
    }
    params = {p.name: p for p in cap.load_params(args.params, "Edt_")}
    units = {u.index: u for u in fc.find_units(emu, {n: params[n].edit_id for n in names})}
    noise = cap.baseline_keys(emu)
    edit_id = params["Edt_Effects_kFx2Type"].edit_id
    chips = {
        False: (args.fx_sram.read_bytes(), script_words(args.fx_script.read_text())),
        True: (args.pno_sram.read_bytes(), script_words(args.pno_script.read_text())),
    }
    bad = 0
    for ty, variation in VARIATIONS.items():
        for index, kind in UNITS.items():
            for seq in sequences(ty):
                ast.restore(emu, blob)
                emu.install_dsp_ports()

                def send(value: int, address: int = units[index].address):
                    return cap.apply_value(emu, address, edit_id, value, 2_000_000)

                steps = captured_steps(send, seq, noise, f"type {ty} {kind}")
                i1 = anchor(steps[-1], ty)
                image, boot = chips[kind in ON_PNO]
                start = {o: power_on(image, boot, i1 + o) for o in variation.words}
                ok = final_words(steps, i1, start) == variation.words
                bad += not ok
                print(f"type {ty} {kind:5} {seq}: {len(steps[-1])} messages, matches {ok}")
    return 1 if bad else 0


def patched(install: list[tuple[int, int]], i1: int, ty: int) -> list[tuple[int, int]]:
    """The install with the words of the variation `ty` in place of the port's."""
    over = {i1 + o: w for o, w in VARIATIONS[ty].words.items()}
    if not over.keys() <= {a for a, _ in install}:
        raise ValueError("the install does not carry every variation word")
    return [(a, over.get(a, w)) for a, w in install]


def null_one(args: argparse.Namespace, work: Path, ty: int, extra: list[str]) -> float:
    """Null of the native port (`--ty ty`, `extra` options) against the last oracle run."""
    mcr.subprocess.run(
        [str(args.release / "fx_live_native"), "mod2", str(work / "in.wav"),
         str(work / "native.wav"), "--ty", str(ty), "--rate", str(mcr.RATE),
         "--amount", str(mcr.AMOUNT), *extra],
        capture_output=True, check=True,
    )  # fmt: skip
    want = live.read_wav(work / "oracle.wav")
    got = live.read_wav(work / "native.wav")
    # the port releases a call one call (4 frames) later, the oracle works in place
    return mcr.null_db(want[mcr.LEAD : -4], got[mcr.LEAD + 4 : len(want)])


def cmd_null(args: argparse.Namespace) -> int:
    work = Path(tempfile.mkdtemp(prefix="modvar_"))
    x = 0.2 * np.random.default_rng(3).standard_normal((mcr.LEAD + mcr.FRAMES, 2))
    x = x.astype(np.float32)
    x[: mcr.LEAD] = 0
    live.write_wav(work / "in.wav", x)
    passes = (mcr.LEAD + mcr.FRAMES) // 4
    print("oracle words     port options                  null dB")
    offsets = {s[1]: s[2] for s in mcr.STAGES if s[0] == 2}
    for ty, variation in VARIATIONS.items():
        base = variation.base
        control = mcr.install(args.release, 2, base, offsets[base], 2)
        own = mcr.install(args.release, 2, ty, offsets[ty], 2)
        for name, words, cases in (
            (f"type {base}", control, ((base, []),)),
            (
                f"variation {ty}",
                patched(own, live.CHOR_I1, ty),
                ((ty, ["--variation-words"]), (ty, [])),
            ),
        ):
            (work / "w.script").write_text(live.script_text(words))
            mcr.oracle(args, work, passes, ["--wav", str(work / "oracle.wav")])
            for port_ty, extra in cases:
                db = null_one(args, work, port_ty, extra)
                print(f"{name:16} --ty {port_ty} {' '.join(extra):19} {db:10.1f}")
    return 0


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    sub = ap.add_subparsers(dest="command", required=True)
    w = sub.add_parser("words")
    w.add_argument("code", type=Path, help="bank0_CODE.bin")
    w.add_argument("sram", type=Path, help="bank0_SRAM.bin")
    w.add_argument("--cache", type=Path, required=True, help="settled emulator snapshot")
    w.add_argument("--params", type=Path, default=live.REPO / "docs/research/arm-edit-params.csv")
    target = live.REPO / "target"
    w.add_argument("--fx-sram", type=Path, default=target / "sram/core1_sram.bin")
    w.add_argument("--pno-sram", type=Path, default=target / "sram_pno/core1_sram.bin")
    w.add_argument("--fx-script", type=Path, default=target / "bulk/fx_core1.script")
    w.add_argument("--pno-script", type=Path, default=target / "bulk/pno_core1.script")
    n = sub.add_parser("null")
    n.add_argument("image", help="FX Core 1 flat SRAM image (ns4_dsp_ldr.py --sram)")
    n.add_argument("--release", type=Path, default=live.REPO / "target" / "release")
    args = ap.parse_args(argv)
    return cmd_words(args) if args.command == "words" else cmd_null(args)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

#!/usr/bin/env python3
r"""Where the synth velocity words act: ORG core 2 oracle runs of a real program recall.

`synth_velocity_law.py` has the laws of the words `V` and `F`; this tool checks what they multiply.
Every run replays the recall of an `arm_dsp_capture.py` file in `sharc-sys` and sends one key word
with the velocity byte replaced (`0x80 + g`). Subcommands:

* `amp`: output words `DM(0xB0000..)` with amp velocity setting `s` against setting 0; the ratio
  must be the word `V = DM(0xC10B4)` on every sample.
* `depth`: a program whose oscillator envelope drives Osc Ctrl (`kOscEnvDst` off), once with
  `kOscEnvVel` on and once with it off (`patch` writes that copy): the modulation word
  `DM(0xC1192)` against level `DM(0xC118E)` times the program's amount times `G / 128`.
* `filter`: filter envelope velocity on with envelope amount `a` against velocity off with
  `a * G / 128`: the cutoff coefficient `DM(0xC2924)` must agree.
* `patch`: copy of a `.ns4p` with one synth sound bit of layer A replaced.

    cargo build --release -p nord-sharc --bin sharc-sys
    uv run python tools/synth_velocity_apply.py amp --capture CAPTURE.txt.gz \
        --sharc-sys target/release/sharc-sys --image DIR/core2_sram.bin --work target/velo

Evidence: `docs/research/synth-velocity.md` section 8. Audio stays in `--work`; only numbers print.
"""

from __future__ import annotations

import argparse
import hashlib
import struct
import subprocess
from pathlib import Path

import numpy as np

# VERIFIED (synth-velocity-law.csv, tools/synth_velocity_law.py): amp velocity strip words 53 of
# strips 0 and 6 for the settings 0..3, at `DM(0xE0035)` and `DM(0xE01A9)`.
AMP_A = (0x3F800000, 0x3F004DCE, 0x3E809BCC, 0x3E00E9F9)
AMP_B = (0x0, 0x3F41FB22, 0x3FAAB6D5, 0x3FEF4782)
AMP_A_ADDR, AMP_B_ADDR = 0xE0035, 0xE01A9
# VERIFIED (run, synth-velocity section 8): slot 0 words.
KEY_WORD = 0xC1DCC
GAIN_V = 0xC10B4
OUTPUT = 0xB0000  # 8 words per pass
OSC_LEVEL, OSC_MOD = 0xC118E, 0xC1192  # osc envelope chain F + 6 and F + 10
CUTOFF_COEFF = 0xC2924
# VERIFIED (synth-knob-laws.md): filter envelope amount (common word 13) and the `kFltEnvVel` pair
# (strip 0 word 19, strip 6 word 19: 1.0 / 0.0 swap).
FLT_AMT, FLT_VEL_OFF, FLT_VEL_ON = 0xE02F5, 0xE0013, 0xE0187
# VERIFIED (synth-knob-laws.md): the oscillator envelope amount with `kOscEnvVel` on travels in
# strip 6 word 14, off in common word 12.
OSC_AMT_VEL, OSC_AMT_PLAIN = 0xE0182, 0xE02F4
KEY_ON_PASS = 300


def effective_g(g: int) -> int:
    """`G`: the key byte 127 acts as 128."""
    return 128 if g >= 127 else g


def f2w(x: float) -> int:
    return struct.unpack("<I", struct.pack("<f", x))[0]


def w2f(w: int) -> float:
    return struct.unpack("<f", struct.pack("<I", w))[0]


def with_velocity(word: int, g: int) -> int:
    """The voice key word with byte 1 replaced by `0x80 + g`."""
    return (word & ~0xFF00) | ((0x80 + g) << 8)


def poke_script(pokes: list[tuple[int, int]], at: int = 1) -> str:
    """`PASS ADDR WORD` lines, one poke each, before pass `at`."""
    return "".join(f"{at} {a:#x} {w:#010x}\n" for a, w in pokes)


def patch_sound_bit(raw: bytes, name: str, value: int) -> bytes:
    """`raw` (`.ns4p`) with the synth sound field `name` of layer A set to `value`."""
    import ns4_synth_fields as nf

    out = bytearray(raw)
    field = nf.BY_NAME[name]
    bit = 8 * nf.NS4P_SYNTH_OFFSET + nf.SOUND_BASES[0] + field.offset
    for k in range(field.width):
        byte, shift = divmod(bit + k, 8)
        mask = 0x80 >> shift
        on = (value >> (field.width - 1 - k)) & 1
        out[byte] = (out[byte] & ~mask) | (mask if on else 0)
    return bytes(out)


def recall(capture: str) -> tuple[list[dict], dict[int, int], int]:
    """Rows of a capture, last recall word per ORG core 2 address, key word of note 60."""
    import arm_dsp_capture as cap

    rows = list(cap.read_rows(Path(capture)))
    last = {
        r["dm"]: r["w2"]
        for r in rows
        if r["phase"] in ("load", "idle") and r["chip"] == "ORG" and r["core"] == 2
    }
    key = next(r["w2"] for r in rows if r["phase"] == "k60" and r["dm"] == KEY_WORD)
    return rows, last, key


def run_dir(work: str, capture: str) -> Path:
    """Script directory of one capture: two captures of one run must not share `load.script`.

    Named after the file and a digest of its full path, so equal file names in different
    directories stay apart.
    """
    digest = hashlib.sha256(str(Path(capture).resolve()).encode()).hexdigest()[:8]
    return Path(work) / f"{Path(capture).name.split('.')[0]}-{digest}"


class Runner:  # pragma: no cover - needs local firmware images
    def __init__(self, ns: argparse.Namespace, capture: str) -> None:
        import synth_e2e_oracle as eo

        rows, self.words, self.key = recall(capture)
        self.sys_bin, self.image = ns.sharc_sys, ns.image
        self.work = run_dir(ns.work, capture)
        self.work.mkdir(parents=True, exist_ok=True)
        self.load = self.work / "load.script"
        self.load.write_text(eo.core2_load_script(rows))

    def run(
        self, g: int, pokes: list[tuple[int, int]], taps: list[tuple[int, int]], passes: int
    ) -> np.ndarray:
        """Tap words per pass (u32) of one held note with key byte `g`."""
        key, over, out = (self.work / n for n in ("key.script", "over.script", "tap.bin"))
        key.write_text(poke_script([(KEY_WORD, with_velocity(self.key, g))], KEY_ON_PASS))
        over.write_text(poke_script(pokes))
        cmd = [self.sys_bin, self.image, "--passes", str(passes), "--warmup", "0", "--epdma"]
        cmd += ["--script-flat", str(self.load)]
        cmd += ["--script-at", f"0:{key}", "--script-at", f"0:{over}"]
        for addr, n in taps:
            cmd += ["--tap", f"{addr:#x}:{n}"]
        cmd += ["--tap-out", str(out)]
        r = subprocess.run(cmd, capture_output=True, text=True, check=False)
        if "tap:" not in r.stdout:
            raise RuntimeError(r.stdout[-800:] + r.stderr[-400:])
        return np.fromfile(out, dtype="<u4").reshape(passes, sum(n for _, n in taps))


#: passes after key-on that the relative figure leaves out
ONSET_PASSES = 5


def gain_error(out: np.ndarray, ref: np.ndarray, gain: float) -> float:
    """Worst `|out / (gain * ref) - 1|` over the samples of `ref` above 1e-4 of its peak."""
    mask = np.abs(ref) > 1e-4 * np.abs(ref).max()
    return float(np.max(np.abs(out[mask] / (gain * ref[mask]) - 1.0)))


def peak_error(out: np.ndarray, ref: np.ndarray, gain: float) -> float:
    """Worst `|out - gain * ref|` over every sample, relative to the peak of `gain * ref`."""
    return float(np.max(np.abs(out - gain * ref)) / np.abs(gain * ref).max())


def amp(ns: argparse.Namespace) -> int:  # pragma: no cover - needs local firmware images
    runner = Runner(ns, ns.capture)
    taps = [(GAIN_V, 1), (OUTPUT, 8)]

    def go(setting: int, g: int) -> tuple[float, np.ndarray]:
        pokes = [(AMP_A_ADDR, AMP_A[setting]), (AMP_B_ADDR, AMP_B[setting])]
        words = runner.run(g, pokes, taps, 16_500)
        f = words.view("<f4").astype(np.float64)
        return float(f[-1, 0]), f[KEY_ON_PASS:, 1:]

    _, ref = go(0, 100)
    print(f"setting 0 ignores g: {np.array_equal(ref, go(0, 10)[1])}")
    # the first passes after key-on and the samples near zero only enter the second figure
    for setting, g in ((1, 40), (2, 100), (3, 10), (3, 100), (3, 127)):
        v, out = go(setting, g)
        print(f"setting {setting} g {g:3d} V {v:.6f} worst |out / (V ref) - 1| = ", end="")
        relative = gain_error(out[ONSET_PASSES:], ref[ONSET_PASSES:], v)
        print(
            f"{relative:.2e}; all samples from key-on, over the peak: {peak_error(out, ref, v):.2e}"
        )
    return 0


def depth(ns: argparse.Namespace) -> int:  # pragma: no cover - needs local firmware images
    on, off = Runner(ns, ns.capture), Runner(ns, ns.control)
    taps = [(OSC_LEVEL, 1), (OSC_MOD, 1)]
    amount = w2f(on.words[OSC_AMT_VEL])
    print(
        f"amount word {amount:.6f}; control common word 12 {w2f(off.words[OSC_AMT_PLAIN]):.6f}, "
        f"strip 6 word 14 {w2f(off.words.get(OSC_AMT_VEL, 0)):.6f}"
    )
    for g in (0, 1, 16, 32, 64, 98, 127):
        row = []
        for runner in (on, off):
            level, mod = runner.run(g, [], taps, 12_000).view("<f4")[-1].astype(float)
            row.append(mod / (level * amount))
        print(f"g {g:3d} mod / (level amount): on {row[0]:.7f} (G/128 {effective_g(g) / 128:.7f}) ")
        print(f"      off {row[1]:.7f}")
    return 0


def filter_depth(ns: argparse.Namespace) -> int:  # pragma: no cover - needs local firmware images
    runner = Runner(ns, ns.capture)
    taps = [(CUTOFF_COEFF, 1)]

    def go(g: int, velocity: bool, amount: float) -> np.ndarray:
        pokes = [
            (FLT_AMT, f2w(amount)),
            (FLT_VEL_OFF, f2w(0.0 if velocity else 1.0)),
            (FLT_VEL_ON, f2w(1.0 if velocity else 0.0)),
        ]
        return runner.run(g, pokes, taps, 2_400).view("<f4")[1_500:, 0].astype(np.float64)

    for g in (16, 32, 64, 98, 127):
        on = go(g, True, 0.5)
        scaled = go(g, False, 0.5 * effective_g(g) / 128)
        full = go(g, False, 0.5)
        print(
            f"g {g:3d} coefficient: worst relative difference to amount * G/128 "
            f"{np.max(np.abs(on / scaled - 1)):.2e}, to the full amount "
            f"{np.max(np.abs(on / full - 1)):.2e}"
        )
    return 0


def patch(ns: argparse.Namespace) -> int:
    Path(ns.out).write_bytes(patch_sound_bit(Path(ns.program).read_bytes(), ns.field, ns.value))
    return 0


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    for name, fn in (("amp", amp), ("depth", depth), ("filter", filter_depth)):
        p = sub.add_parser(name)
        for a in ("--capture", "--sharc-sys", "--image", "--work"):
            p.add_argument(a, required=True)
        if name == "depth":
            p.add_argument("--control", required=True)
        p.set_defaults(fn=fn)
    p = sub.add_parser("patch")
    p.add_argument("program")
    p.add_argument("out")
    p.add_argument("field")
    p.add_argument("value", type=int)
    p.set_defaults(fn=patch)
    ns = ap.parse_args(argv)
    return ns.fn(ns)


if __name__ == "__main__":  # pragma: no cover
    raise SystemExit(main())

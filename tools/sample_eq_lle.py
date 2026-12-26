#!/usr/bin/env python3
"""The six rows of the bank `0x2f730c` as the per-voice peaking EQ of PNO core 2 (ns4-98f3).

`arm_swept_bank_law.py` gives what the ARM sends: six tables per object, indexed by key. This
module gives what the DSP does with them, and checks it by **running the firmware's own code** in
the repo's SHARC interpreter (`sharc-run`) against the model below.

* Note-on (`0x120522`): the gain pair is blended by the velocity weight on the raw float bits, and
  the sign of `gain - 1` picks one of two coefficient triples.
* Audio loop (`0x124EA8`): a Chamberlin state variable filter whose band output is added to the
  dry signal, two frames per pass.

| Row | Name | Used when | Role |
|---:|---|---|---|
| 0 / 1 | `A` / `B` | cut / boost | band gain `K` (stored as `(g - 1) K`) |
| 2 / 3 | `A'` / `B'` | cut / boost | damping `q` (the ARM sends `-q`) |
| 4 / 5 | `C` / `C'` | cut / boost | frequency coefficient `f` |

Note: `docs/research/fx-swept-bank-eq.md`.

    cargo build --release -p nord-sharc --bin sharc-run
    uv run python tools/sample_eq_lle.py verify target/fw_unpacked/bank0_CODE.bin \\
        --sharc-run target/release/sharc-run
    uv run python tools/sample_eq_lle.py response target/fw_unpacked/bank0_CODE.bin
"""

from __future__ import annotations

import argparse
import cmath
import math
import random
import re
import struct
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path

if __package__ in (None, ""):
    sys.path.insert(0, str(Path(__file__).resolve().parent))

import arm_swept_bank_law as bank  # noqa: E402

#: EMPIRICAL (`docs/research/dsp-frame-rate.md`): the DSP frame rate the peaks are measured at.
FRAME_RATE = 43_402.34
#: VERIFIED (`verify`): short word entry points of PNO core 2 (OS v1.66 loader image).
NOTE_ON_ENTRY, AUDIO_ENTRY = 0x120522, 0x124EA8
#: VERIFIED (`verify`): instructions of each section, up to its last coefficient / output store.
NOTE_ON_STEPS, AUDIO_STEPS = 27, 40
#: ASSUMED cause, measured bound: the interpreter keeps 40 bit registers (RND32 = 0) and stores
#: the top 32, while the model rounds to 32 bits after every operation.
TOLERANCE = 5e-6
#: Row indices of the three roles, `(cut, boost)`.
GAIN_ROWS, DAMP_ROWS, FREQ_ROWS = (0, 1), (2, 3), (4, 5)


def f32(x: float) -> float:
    return struct.unpack("<f", struct.pack("<f", x))[0]


def bits(x: float) -> int:
    return struct.unpack("<I", struct.pack("<f", x))[0]


def value(word: int) -> float:
    return struct.unpack("<f", struct.pack("<I", word & 0xFFFF_FFFF))[0]


def unpack_short(word: int) -> float:
    """SHARC `FUNPACK` of a 16 bit short float (the inverse of `bank.short_float`)."""
    sign, exponent, mantissa = word >> 15 & 1, word >> 11 & 0xF, word & 0x7FF
    return value(sign << 31 | (exponent + 120) << 23 | mantissa << 12)


def blend(low: float, high: float, weight: int) -> float:
    """`low + (high - low) * weight` on the float **bit patterns**, `weight` in Q1.31."""
    a, b = bits(low), bits(high)

    def ssf(x: int) -> int:
        signed = x - (1 << 32) if x >> 31 else x
        return (signed * weight) >> 31

    return value(a - ssf(a) + ssf(b))


@dataclass(frozen=True)
class Coefficients:
    """What the note-on stores in the voice: `(g - 1) K`, `-q` and `f`."""

    band_gain: float
    neg_damping: float
    freq: float


def select(rows: list, index: int, gain: float) -> Coefficients:
    """Coefficients of `gain` at table `index`; `rows` are the six rows of one set."""
    boost = int(not gain - 1.0 < 0.0)
    k = unpack_short(bank.short_float(rows[GAIN_ROWS[boost]][index]))
    return Coefficients(
        f32(f32(gain - 1.0) * k),
        f32(-rows[DAMP_ROWS[boost]][index]),
        f32(rows[FREQ_ROWS[boost]][index]),
    )


def step(x: float, c: Coefficients, band: float, low: float) -> tuple[float, float, float]:
    """One frame: `(output, band, low)`, dry gain 1, single precision in the firmware order."""
    low = f32(low + f32(band * c.freq))
    high = f32(x + f32(f32(band * c.neg_damping) - low))
    band = f32(band + f32(high * c.freq))
    return f32(x + f32(band * c.band_gain)), band, low


def response_db(c: Coefficients, hz: float, rate: float = FRAME_RATE) -> float:
    """Magnitude of the filter at `hz` in dB (the recurrence of `step`, solved for `z`)."""
    zi = cmath.exp(-2j * math.pi * hz / rate)
    f, q = c.freq, -c.neg_damping
    band = f / ((1 - zi) + f * f * zi / (1 - zi) + f * q * zi)
    return 20 * math.log10(abs(1 + c.band_gain * band))


def peak(c: Coefficients, rate: float = FRAME_RATE, points: int = 4000) -> tuple[float, float]:
    """`(frequency, dB)` of the largest deviation from 0 dB on a log grid from 20 Hz."""
    top = rate * 0.499
    best = (20.0, 0.0)
    for i in range(points + 1):
        hz = 20.0 * (top / 20.0) ** (i / points)
        db = response_db(c, hz, rate)
        if abs(db) > abs(best[1]):
            best = (hz, db)
    return best


def centre_hz(index: int) -> float:
    """The frequency the ARM law puts at table `index` (65 Hz to 8 kHz, logarithmic)."""
    return bank.F_LOW_HZ * math.exp(bank.F_LOG_SPAN * index / (bank.STEPS - 1))


def error(word: int, want: float) -> float:
    """Difference between a stored word and the model, relative to `max(|want|, 0.01)`."""
    return abs(value(word) - want) / max(abs(want), 0.01)


def parse_dumps(text: str) -> dict[int, list[int]]:
    """`{address: words}` from the `DM(0x..): a b c` lines of `sharc-run --dump`."""
    out = {}
    for m in re.finditer(r"^DM\(0x([0-9a-f]+)\.\.\): (.*)$", text, re.M):
        out[int(m.group(1), 16)] = [int(w, 16) for w in m.group(2).split()]
    return out


# Scratch data memory of the runs: table block, voice block, buffers and pointer cell.
TABLES, VOICE, BUFFERS, POINTERS, SCALARS = 0xC8800, 0xC8100, 0xC8200, 0xC8300, 0xC8400


def run_dsp(
    binary: Path, image: Path, entry: int, steps: int, regs: dict[str, int], pokes: dict[int, int]
) -> dict[int, list[int]]:  # pragma: no cover - needs the firmware image
    cmd = [str(binary), str(image), hex(entry), str(steps)]
    for name, word in regs.items():
        cmd += ["--set", f"{name}={word:#x}"]
    for address, word in pokes.items():
        cmd += ["--poke", f"0:{address:#x}={word:#x}"]
    cmd += ["--dump", f"{VOICE - 32:#x}:32", "--dump", f"{BUFFERS - 16:#x}:16"]
    out = subprocess.run(cmd, check=True, capture_output=True, text=True).stdout
    return parse_dumps(out)


def check_case(
    binary: Path, image: Path, rows: list, rng: random.Random
) -> list[tuple[str, float]]:  # pragma: no cover - needs the firmware image
    """One random key, gain pair, velocity, input and state: note-on, then one audio pass."""
    index = rng.randrange(128)
    low_gain, high_gain = (10 ** (rng.uniform(-20, 20) / 20) for _ in range(2))
    weight = rng.choice([0, 0x7FFF_FFFF, rng.randrange(0x8000_0000)])
    pair = bank.short_float(high_gain) << 16 | bank.short_float(low_gain)
    a, b, a2, b2, c, c2 = (row[index] for row in rows)
    words = [
        pair,
        bank.short_float(b) << 16 | bank.short_float(a),
        bits(c2),
        bits(c),
        bits(-b2),
        bits(-a2),
    ]
    pokes = {TABLES + index + 129 * k: w for k, w in enumerate(words)}
    pokes[SCALARS + 9] = bits(1.0)  # dry gain
    got = run_dsp(
        binary,
        image,
        NOTE_ON_ENTRY,
        NOTE_ON_STEPS,
        {"I6": TABLES + index, "M3": 129, "R6": weight, "R5": 8, "I4": SCALARS, "I7": VOICE},
        pokes,
    )[VOICE - 32]
    gain = blend(unpack_short(pair & 0xFFFF), unpack_short(pair >> 16), weight)
    want = select(rows, index, gain)
    stored = {"band_gain": got[32 - 25], "freq": got[32 - 29], "neg_damping": got[32 - 28]}
    errors = [
        (f"note-on {name} key {index}", error(word, getattr(want, name)))
        for name, word in stored.items()
    ]

    x = [f32(rng.uniform(-0.5, 0.5)) for _ in range(2)]
    band, lo = (f32(rng.uniform(-0.1, 0.1)) for _ in range(2))
    one = bits(1.0)
    pokes = {
        POINTERS - 18: VOICE,
        VOICE - 32: one,
        VOICE - 31: one,
        VOICE - 30: one,
        VOICE - 22: one,
        VOICE - 29: stored["freq"],
        VOICE - 28: stored["neg_damping"],
        VOICE - 26: one,
        VOICE - 25: stored["band_gain"],
        VOICE - 16: bits(band),
        VOICE - 14: bits(lo),
        BUFFERS - 13: bits(x[0]),
        BUFFERS - 11: bits(x[1]),
    }
    dumps = run_dsp(binary, image, AUDIO_ENTRY, AUDIO_STEPS, {"I3": POINTERS, "I2": BUFFERS}, pokes)
    voice, buffers = dumps[VOICE - 32], dumps[BUFFERS - 16]
    out = []
    for sample in x:
        y, band, lo = step(sample, want, band, lo)
        out.append(y)
    pairs = (
        ("out 0", buffers[16 - 13], out[0]),
        ("out 1", buffers[16 - 11], out[1]),
        ("band", voice[32 - 16], band),
        ("low", voice[32 - 14], lo),
    )
    return errors + [(f"audio {name} key {index}", error(word, v)) for name, word, v in pairs]


def pno_core2_image(code: bytes) -> bytes:
    import arm_fx_defaults as fd

    return fd.load_images(code)[("PNO", 2)]


def cmd_verify(ns: argparse.Namespace) -> int:  # pragma: no cover - needs the firmware image
    code = ns.image.read_bytes()
    rng = random.Random(ns.seed)
    sets = [bank.read_rows(code, s) for s in range(3)]
    with tempfile.TemporaryDirectory() as tmp:
        image = Path(tmp) / "pno2.bin"
        image.write_bytes(pno_core2_image(code))
        errors = [
            e
            for i in range(ns.cases)
            for e in check_case(ns.sharc_run, image, sets[i % 3], rng)
        ]
    over = [e for e in errors if not e[1] <= TOLERANCE]
    for name, err in over[:20]:
        print(f"{name}: {err:.2e}")
    worst = max(err for _, err in errors)
    print(f"{ns.cases} cases, {len(errors)} words, {len(over)} over {TOLERANCE:g}, max {worst:.2e}")
    return int(bool(over))


def cmd_response(ns: argparse.Namespace) -> int:  # pragma: no cover - needs the local firmware
    code = ns.image.read_bytes()
    print("select,gain_db,index,centre_hz,peak_hz,peak_db")
    for selector, row_set in sorted(bank.ROW_SET.items()):
        rows = bank.read_rows(code, row_set)
        for gain_db in (12.0, -12.0):
            for index in (0, 32, 64, 96, 127):
                hz, db = peak(select(rows, index, 10 ** (gain_db / 20)))
                print(
                    f"{selector},{gain_db:.0f},{index},{centre_hz(index):.1f},{hz:.1f},{db:.2f}"
                )
    return 0


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - thin CLI
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    v = sub.add_parser("verify")
    v.add_argument("image", type=Path)
    v.add_argument("--sharc-run", type=Path, required=True)
    v.add_argument("--seed", type=int, default=1)
    v.add_argument("--cases", type=int, default=300)
    v.set_defaults(func=cmd_verify)
    r = sub.add_parser("response")
    r.add_argument("image", type=Path)
    r.set_defaults(func=cmd_response)
    ns = ap.parse_args(argv)
    return ns.func(ns)


if __name__ == "__main__":
    sys.exit(main())

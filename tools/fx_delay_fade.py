#!/usr/bin/env python3
"""The organ delay's time cross-fade on the SHARC oracle (`fw_delay_fade`).

Calls the organ routine `0x1208D9` (PNO image, core 1) in `sharc-fx` on the synthetic context of
`fx_delay_level`, with a filled ring and silent input:

* `weight`: after `n` calls with the ARM's step `30.199293` the weight word `c[0x17]` is
  `min(30 n, 32768)`;
* `mix`: with the step at 0, the output at weight `x` is `new x/32768 + old (1 - x/32768)`, where
  `old` and `new` are the outputs at weights 0 and 32768.

    cargo build --release -p nord-sharc --bin sharc-fx
    python tools/fx_delay_fade.py pno_core1_sram.bin

Findings: `docs/research/fx-delay-fade.md`. Only derived numbers are printed (D20, D128).
"""

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fx_delay_level as level  # noqa: E402
from fx_pe import fpack  # noqa: E402

#: VERIFIED: the ARM's ramp word (`docs/research/fx-delay-time.md` s2)
STEP_WORD = 30.199293
FULL = 32768
CALLS = (1, 10, 100, 1085, 1092, 1093, 1100)
WEIGHTS = (0, 8192, 16384, 24576, FULL)
#: ring words below the write pointer that the two taps can reach
REACH = 128


def expected_weight(calls: int) -> int:
    return min(30 * calls, FULL)


def poke_words(c17: float, c19: float, new: float, old: float) -> dict[int, int]:
    """`{address: word}` of the tap words and a ring whose level rises with the distance."""
    ctx = {0x15: new, 0x16: old, 0x17: c17, 0x18: c17, 0x19: c19}
    words = {level.CTX + o: level.bits(v) for o, v in ctx.items()}
    words[level.CTX + 0x1A] = level.ORGAN_LINE
    words[level.CTX + 0x21] = level.ORGAN_LEN * 16
    for k in range(1, REACH):
        words[level.ORGAN_LINE - k] = fpack(level.bits(k / (2 * REACH)))
    return words


def run(image: str, binary: Path, calls: int, pokes: dict[int, int]) -> dict[int, int]:
    """`{address: word}` after the last of `calls` calls on silent input."""
    args = level.oracle_args("organ", [[0.0] * 4 for _ in range(calls)])
    for address, word in pokes.items():
        args += ["--poke", f"{address:#x}={word:#x}"]
    args += ["--dump", f"{level.CTX + 0x17:#x}:1", "--dump", f"{level.FRAMES:#x}:4"]
    out = subprocess.run([str(binary), image, *args], capture_output=True, text=True, check=True)
    return level.parse_calls(out.stdout)[-1]


def mix_error(outputs: dict[int, list[float]]) -> float:
    """Largest distance of an output from the linear mix of the two end outputs."""
    old, new = outputs[0], outputs[FULL]
    return max(
        abs(got - (o * (1 - x / FULL) + n * x / FULL))
        for x, row in outputs.items()
        for got, o, n in zip(row, old, new, strict=True)
    )


def main(argv: list[str] | None = None) -> int:  # pragma: no cover - needs the oracle
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawTextHelpFormatter)
    ap.add_argument("image", help="PNO core 1 flat SRAM image")
    ap.add_argument("--binary", type=Path, default=Path("target/release/sharc-fx"))
    args = ap.parse_args(argv)
    bad = 0
    for n in CALLS:
        got = run(args.image, args.binary, n, poke_words(0, STEP_WORD, 20.0, 40.0))
        x = got[level.CTX + 0x17]
        bad += x != expected_weight(n)
        print(f"calls {n:5}: weight {x:6} expected {expected_weight(n)}")
    outputs = {}
    for x in WEIGHTS:
        # the weight word is an integer in the routine
        pokes = poke_words(0, 0.0, 20.0, 40.0)
        pokes[level.CTX + 0x17] = pokes[level.CTX + 0x18] = x
        got = run(args.image, args.binary, 1, pokes)
        outputs[x] = [level.value(got[level.FRAMES + i]) for i in range(4)]
        print(f"weight {x:5}: out {[round(v, 6) for v in outputs[x]]}")
    spread = max(abs(a - b) for a, b in zip(outputs[0], outputs[FULL], strict=True))
    err = mix_error(outputs)
    print(f"end outputs differ by {spread:.6f}; mix law error {err:.2e}")
    return int(bool(bad) or spread < 1e-3 or err > 1e-4)


if __name__ == "__main__":  # pragma: no cover
    sys.exit(main())

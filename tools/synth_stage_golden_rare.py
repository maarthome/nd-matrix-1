#!/usr/bin/env python3
"""Golden grids of the four unused ANALOG stages for the Rust port (`synth/fw_rare.rs`).

    python tools/synth_stage_golden_rare.py > crates/nord-core/src/synth/tests_fw_rare_golden.rs

Derived values of the bit-exact models in `tools/synth_stage_rare.py` (checked against the SHARC
oracle by `tools/synth_wave_oracle.py --stage 0x121867 / 0x1219C3 / 0x12255D / 0x1230DF`): one
oscillator per row, own weight 1, gain 1. Only derived values appear.
"""

from __future__ import annotations

import sys
from pathlib import Path

if __package__ in (None, ""):
    sys.path.insert(0, str(Path(__file__).resolve().parent))
import synth_stage_golden as g
import synth_stage_golden8 as g8
import synth_stage_rare as rare
import synth_stage_sync1 as sync1
import synth_wave_model as m

SHAPES = (0.0, 0.25, 0.5, 0.7, 1.0)
INCREMENTS = (*g.INCREMENTS, 0.15, 0.3)  # cycles per sample
#: Start phase words across the whole cycle, just under the wraps and edges (pulse edges at 0 and
#: 3/4, saw wraps at every quarter, SHAPE SINE 6 peaks at 0 and 1/2).
STARTS = (
    0x00000100,
    0x1FF00000,
    0x3FF00000,
    0x5A000000,
    0x7FF00000,
    0x9C000000,
    0xBFF00000,
    0xFFF00000,
)
SAMPLES = 2  # per pitch, shape and start

#: name -> (stage model, phase step of one sample as a fraction of the increment word)
STAGES = {
    "SUB1": (rare.stage_sub1, lambda inc: sync1.ssfr(inc, 0x20000000)),
    "SUB2": (rare.stage_sub2, lambda inc: sync1.ssfr(inc, 0x40000000)),
    "SYNC0": (rare.stage_sync0, lambda inc: inc),
    "SS6": (rare.stage_shape_sine6, lambda inc: inc),
}


def rows(name: str) -> list[tuple[int, int, int, int]]:
    """`(phase, increment, shape, sample)` bits of one oscillator of stage `name`."""
    stage, step = STAGES[name]
    out_rows = []
    for dt in INCREMENTS:
        for shape in SHAPES:
            for ph0 in STARTS:
                ln = g8.blank(
                    pitch=m.f2u(2.0 * g.f32(dt)), phase1=ph0, phase2=0, spread=m.f2u(shape)
                )
                out, _, _ = stage([ln, ln])
                inc = rare.increments(ln)[0]
                for k in range(1, SAMPLES + 1):
                    u = m.u32(ph0 + k * step(inc)) / 2**32
                    out_rows.append((m.f2u(u), m.f2u(inc / 2**32), m.f2u(shape), out[0][k - 1]))
    return out_rows


def rust() -> str:
    parts = [
        "//! Firmware parity of the unused ANALOG stages (`fw_rare.rs`).\n"
        "//!\n"
        "//! Derived values only, made by `python tools/synth_stage_golden_rare.py > <file>` from\n"
        "//! the bit-exact models (`docs/research/synth-stage-models-rare.md`).\n"
    ]
    counts = []
    for name in STAGES:
        table = rows(name)
        counts.append((name, len(table)))
        for i, field in enumerate(("PHASE", "DT", "SHAPE", "OUT")):
            parts.append(g.words_rust(f"{name}_{field}", [r[i] for r in table]))
    checks = "".join(f"    assert_eq!({n}_OUT.len(), {c});\n" for n, c in counts)
    checks += "".join(
        f"    assert!({n}_OUT.iter().all(|&w| f32::from_bits(w).is_finite()));\n" for n, _ in counts
    )
    tail = f"\n#[test]\nfn golden_tables_have_the_documented_shape() {{\n{checks}}}\n"
    return "\n".join(parts) + tail


if __name__ == "__main__":
    sys.stdout.write(rust())

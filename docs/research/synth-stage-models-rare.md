# Synth stage models: SUB OSC 1 and 2, SYNC 0, SHAPE SINE 6

- **Checked date:** 2026-12-23
- **Sources:** ORG core 2 DSP image (OS v1.66, local only, `target/dsp/dsp_image_2_ORG.d/core2_sram.bin`); the repo's SHARC oracle `tools/synth_wave_oracle.py`; wave to stage map `data/synth-wave-types.csv`.
- **Question:** what do the four ANALOG waves that still played a stand-in (plain saw or sine) compute?

No factory program selects any of them (`synth.osc.fallback`, [feature-gap-census](feature-gap-census.md)).

## Method

Each stage was modelled in Python (`tools/synth_stage_rare.py`) and compared word for word with the oracle running the stage on random lanes (both oscillators, random pitch, phase, spread and P block):

```bash
python3 tools/synth_wave_oracle.py --image target/dsp/dsp_image_2_ORG.d/core2_sram.bin --stage 0x121867 --trials 200
```

| Stage | Wave | Output words equal |
|---|---|---|
| `0x121867` | SUB OSC 1 | 1600 of 1600 |
| `0x1219C3` | SUB OSC 2 | 1600 of 1600 |
| `0x12255D` | SYNC 0 | 1600 of 1600 |
| `0x1230DF` | SHAPE SINE 6 | 1600 of 1600 |

The oracle needs a local image, so CI checks the Rust cores against derived goldens of the models instead (`tools/synth_stage_golden_rare.py`, test `synth::fw_rare`): 480 samples per stage, 6 pitches (0.002 to 0.3 cycles per sample), 5 values of `s5` and 8 start phases across the cycle, just under the wraps and edges.

| Core | Largest difference seen | Bound the test asserts |
|---|---|---|
| SUB OSC 1 | 4.6e-5 (pulse edge) | 1e-4 |
| SUB OSC 2 | 7.9e-6 | 2e-5 |
| SYNC 0 | 1.1e-6 | 5e-6 |
| SHAPE SINE 6 | 9.0e-5 (peak, `s5` = 1) | 2e-4 |

These are `f32` rounding where the curve is steep.

## Laws

`x` is the phase in cycles, `u` a sub phase, `a` twice the increment per SY frame, `s` the Osc Ctrl word `DM(-5)`, `sine(p) = -cos(2 pi p)`, `saw` the band-limited parabola difference helper, `g(p)` the pitch fade at the increment `p`.

| Wave | Signal | Sub phase |
|---|---|---|
| SUB OSC 1 | `(saw(4u) g(a) (1 - s) + s g(a / 4) pulse(u, width 3/4)) (1 - 0.15 s)`: a pulse two octaves below the saw | `inc / 4` per sample |
| SUB OSC 2 | `saw(2u) g(a) (1 - s) + s g(a / 2) sine(u + 1/4)`: a sine one octave below the saw | `inc / 2` per sample |
| SYNC 0 | `((0.5 - 0.5 sine(x)) sine(h x) + sine(h / 2 + 1/4) / (2 pi h (1 - h^2))) g(h a)`, `x` signed, `h = T(s)` the SYNC table ratio; the offset is `1/4` where the denominator is 0 | none |
| SHAPE SINE 6 | `sine(x + 1/4) / (1 + k^2 + 2 k sine(2x)) (1 - 0.7 k) g(a)`, `k = s max(0, 0.98 - 8 a)` | none |

Two details of the fixed-point form that the `f32` cores drop: SYNC 0 keeps the sign of the mix when the level is 0 (a `-0.0` word), and SHAPE SINE 6 uses the increment of oscillator 1 for both oscillators.

## Implications

- Opt-in `--synth-fw-rare-waves` plays the four stages in the strip chain ([synth-engine spec](../specs/synth-engine.md) section 4.3, [D1415](../decisions/D1415-unused-analog-wave-stages.md)); with it off nothing changes.
- Osc Ctrl reaches all four through `--synth-fw-osc-ctrl`, as for the other stages that read `DM(-5)`.

## Follow-ups

- Level: the four waves have no row in the level table, like SUB OSC 0 (`PWave::Other`). ASSUMED until measured.
- Unison: as for the other stage waves, the knob needs `--synth-stage-unison`; a stand-in saw had the classic unison voices.
- The check is of the stage alone (the oracle), not of a whole voice through filter and FX.

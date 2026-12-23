# Fine / coarse tune, PURE waves and SYNC pulses against the firmware

- **Checked:** 2026-12-23
- **Sources (local, never committed):** OS v1.66 `bank0_CODE.bin` / `bank0_SRAM.bin` in the ARM harness (settled snapshot), ORG core 2 image (`tools/ns4_dsp_images.py`, `tools/ns4_dsp_ldr.py --sram`), `sharc-org`.
- **Question:** are the synth scales the engine assumes (oscillator tune, PURE pulse widths, PURE sine / triangle, SYNC pulse 33 / 10) the firmware's?

## 1. Short answer

| Item | Firmware | Engine before | Tag |
|---|---|---|---|
| Fine / coarse tune | common word 0 `= (coarse + fine / 100) x 2^24` (Q8.24 semitones) | `fine + 100 coarse` cents: equal | VERIFIED (ARM run) |
| PURE pulse widths | `2 x DM(0xC15AE) / 2^32` = 1/2, 1/3, 1/10 | 0.5, 0.33, 0.10, polyBLEP, with DC | VERIFIED (ARM words, oracle stage) |
| SYNC pulse 33 / 10 | stage `0x122C5C` with words `0x55555580`, `0x73333300` | the idle word of SYNC square | VERIFIED (ARM words, oracle stage) |
| PURE sine / triangle | stages `0x120CD0`, `0x121183` | `sin` / naive triangle | VERIFIED (oracle stage) |

## 2. Tune

`tools/synth_tune_law.py` sets both value cells of layer A and dispatches `kOscTuneCoarse` (0x12A) and `kOscTuneFine` (0x129) in both orders, checking every word sent. Each id sends the sum of the values applied so far: the first carries its own term alone, the second the sum.

```
uv run --with unicorn --with capstone python tools/synth_tune_law.py \
    target/fw_unpacked/bank0_CODE.bin target/fw_unpacked/bank0_SRAM.bin --cache target/settled.snap
487 coarse/fine pairs, 5844 words, 0 mismatches, worst 1 steps of 2^-24 semitone
```

So the two ids do not overwrite each other. This corrects "the last write wins" in [synth-knob-laws](synth-knob-laws.md). The same law at program recall, which also covers the stored fields, is VERIFIED in [synth-knob-laws](synth-knob-laws.md#program-recall-of-the-tune-word).

## 3. Pulse words

The strip apply function writes `DM(0xC15AE)` per wave type ([data/synth-p-words.csv](data/synth-p-words.csv)). A re-run of `tools/synth_p_writer.py capture --variants 1` reproduced the rows of types 3, 4, 5, 30, 31, 32 exactly. No other wave of the two categories has a row.

## 4. Stages

`python tools/synth_wave_oracle.py --image <core2_sram.bin> --stage <pc>` (random pitch ratios, weights, gain, phases and pulse words):

| Stage | Result |
|---|---|
| `0x120CD0` sine | 320 of 320 output words equal |
| `0x121183` triangle | 320 of 320 |
| `0x121B99` pulse | 320 of 320 |
| `0x122C5C` SYNC 3..5 | 320 of 320 |

Port: `synth/fw_pure.rs`. It is not bit exact: against the models it stays under 2e-6 (sine) and 2e-5 (the rest) on the grid of `tools/synth_stage_golden12.py` (8 start phases over the cycle, 8 increments from 0.002 to 0.47 cycles per sample, through the fades). Forms used:

- sine: `g u (c12 + q (c14 + q (c16 + q c18)))`, `u = 4 |frac(t + 3/4) - 1/2| - 1`, `q = u^2`, `g = 2.1701.. (B + clip(A - f, +-B))`, `f = 2 i`.
- triangle: `g(i) (P(t, f 4/3) - P(t - 1/2, f 16/9))`, `P(p, r) = xo^2 - (1 - min(1, |x / 2f|))^3 r`, `x = 2 p` wrapped to `[-1, 1)`, `xo = 2 p - 1`.
- pulse: `g(i) (s(t) - s(t - d))`, `s` the firmware saw core, `d` the duty.

`i` is cycles per SY frame, so fades and windows keep their Hz at any engine rate.

## 5. Factory renders before and after the default

`optin_sweep` over the 384 programs of the factory backup at main `501309a8` (engine defaults, 96,000 frames per program): "after" is the default with D1319, "before" is `--legacy-synth-pure-waves`.

```
printf 'legacy-pure: --legacy-synth-pure-waves\n' > variants.txt
cargo run --release -p nord-tools --bin optin_sweep -- <backup.ns4b> variants.txt
```

13 programs differ, 371 render bit-identical audio. RMS change median 0.019 dB, max 0.489 dB; largest peak change 0.573 dB; no clipping, NaN or Inf in the changed programs. The last column is the energy of the difference relative to the old render.

| Program | RMS before | RMS after | RMS change dB | Peak before | Peak after | Difference vs before, dB |
|---|---|---|---|---|---|---|
| Bank A/Pinky Lead | 0.14812 | 0.14775 | -0.022 | 0.6146 | 0.6188 | -28.8 |
| Bank B/Sync Pulse Whl | 0.21647 | 0.21073 | -0.233 | 0.7077 | 0.6625 | -2.6 |
| Bank B/Unity Whl | 0.07788 | 0.07362 | -0.489 | 0.3872 | 0.4006 | -9.5 |
| Bank C/Lyle Lead J3 | 0.02690 | 0.02676 | -0.045 | 0.0588 | 0.0577 | -34.5 |
| Bank D/Chip Bass | 0.00952 | 0.00946 | -0.057 | 0.1291 | 0.1246 | -26.0 |
| Bank D/Hera Pad Whl | 0.15289 | 0.14960 | -0.189 | 0.6187 | 0.6348 | -14.2 |
| Bank D/Rose Synth Piano | 0.04075 | 0.04075 | +0.000 | 0.2744 | 0.2744 | -107.3 |
| Bank E/Flammable AT | 0.08374 | 0.08374 | +0.000 | 0.2741 | 0.2741 | -108.2 |
| Bank E/J3 Soul Lead | 0.03345 | 0.03352 | +0.019 | 0.1204 | 0.1209 | -30.7 |
| Bank F/90s Organ | 0.08940 | 0.08940 | +0.000 | 0.7228 | 0.7228 | -104.7 |
| Bank F/Circus Box | 0.02245 | 0.02245 | -0.001 | 0.3263 | 0.3262 | -66.3 |
| Bank F/Fresh Air Keys | 0.04433 | 0.04433 | +0.000 | 0.2850 | 0.2850 | -121.1 |
| Bank F/ZigZag Arp J3 | 0.00309 | 0.00309 | -0.008 | 0.0130 | 0.0123 | -23.2 |

The D22 17-clip guard (PR #1304, head `53a8c686`) is unchanged at 3.5047 with byte-identical renders: those clips use none of these waves. No hardware recording of them was compared.

## Implications

- Tune needs no code change.
- The default render of PURE sine, triangle, pulses and SYNC pulses follows the firmware (D1319; `--legacy-synth-pure-waves` turns it off). The PURE stages do not read Osc Ctrl; the SYNC pulse stage does, as its spread word.
- Level (`P[16]` 0.175 / 0.2 / 0.25 per pulse) stays with the P table.

## Follow-ups

1. A hardware recording of one of these waves: none of the 17 D22 clips uses them.
2. SHAPE saw (`0x12169D`) is a separate opt-in ([synth-shape-saw](synth-shape-saw.md)).

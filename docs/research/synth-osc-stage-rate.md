# 9 to 18 kHz: the native saw, pulse and triangle are darker than the firmware's

- **Checked:** 2026-12-26, OS v1.66, release build.
- **Sources (local, never committed):** OS v1.66 images; the factory bank; `lle_census_native` and `lle_engine_run` through `tools/lle_full_census.py` (effects off, velocity 100). Bare oscillator programs: the factory `Smooth Lead` with layer A set to PURE sine, triangle, saw or square, filter, unison, vibrato, LFO, glide and oscillator envelope off (`ns4 convert`, not committed). Data (program names and derived numbers only): [data/synth-osc-stage-rate.csv](data/synth-osc-stage-rate.csv).
- **Question:** [native-vs-lle-full-sound](native-vs-lle-full-sound.md) section 8 and [lle-air-decimation](lle-air-decimation.md) leave a synth 9 to 18 kHz gap unattributed. Which side is wrong?

Tags follow `.agents/rules/provenance-in-code.md`. Every number is **EMPIRICAL**: one run of each.

## 1. Answer

For the saw, the PURE pulse and the PURE triangle, the native side. The firmware saw helper takes an increment `i`: its wrap step is `i` wide each side and its level fades from a knee at `i = 0.115`. The port (`SawModel::FirmwareSy`) gives it `f / F` (cycles per SY frame, `F` = 43,402 Hz). The LLE behaves as `f / 2F` (cycles per stage sample). The native step is then twice as wide in Hz and the knee sits at 5 kHz instead of 10 kHz.

## 2. One oscillator, note 60, harmonics in dB relative to the first

| Harmonic (kHz) | Ideal saw | LLE | Native default | Native `--synth-osc-stage-rate` |
|---|---:|---:|---:|---:|
| 9 (2.4) | -19.1 | -19.2 | -19.4 | -19.2 |
| 19 (5.0) | -25.6 | -26.0 | -27.1 | -26.0 |
| 35 (9.2) | -30.9 | -32.2 | -36.4 | -32.3 |
| 49 (12.8) | -33.8 | -36.4 | -45.4 | -36.5 |
| 61 (16.0) | -35.7 | -39.8 | -55.7 | -40.0 |
| 65 (17.0) | -36.3 | -40.9 | -60.2 | -41.1 |

The square gives the same numbers. The triangle: LLE -76.4 at harmonic 61, default -98.1, switch -76.6. Over 9 to 18 kHz against the total the switch is within 0.2 dB of the LLE for all three (default 6.9, 6.8 and 7.2 dB under). The sine is unchanged.

The LLE's extra droop against the ideal (-1.3, -4.1, -4.6 dB at 9, 16, 17 kHz) is the two increment step at `i = f / 2F`: its response is `sinc^2(2 f / 2F)`, -1.3, -4.1 and -4.6 dB.

## 3. High notes (saw, layer octave +1)

| Fundamental (kHz) | First harmonic, level against note 60: LLE | Default | Switch |
|---|---:|---:|---:|
| 2.1 | 0.0 | -0.2 | 0.0 |
| 5.6 | -0.5 | -3.0 | -0.5 |
| 6.6 | -0.7 | -6.3 | -0.7 |
| 8.4 | -1.1 | -14.3 | -1.1 |

The LLE shows no fade up to 8.4 kHz. Harmonics below 17 kHz agree with the switch within 0.2 dB (relative to the first); the third harmonic of 6.6 kHz (19.9 kHz) is 3 dB lower with the switch.

## 4. The 26 factory programs of [lle-air-decimation](lle-air-decimation.md)

Native minus LLE, 9 to 18 kHz against the total, 50 to 380 ms.

| | Default | Switch |
|---|---:|---:|
| Median gap | -5.4 dB | -3.9 dB |
| Median absolute gap | 6.6 dB | 5.3 dB |
| Programs closer / further by over 0.5 dB | | 8 / 1 |

Third octave colour of the same programs: 4 closer by over 0.5 dB, none further. The one further in the air band is `Replica Lead` (-1.4 to +5.3 dB). Programs on other waves do not move; their gaps (`Big Synth Whl`, `Broken Chip`, `Detuned Fanfare`, `Trumpet Synth`) are not attributed here.

## 5. The rest of the old figure

- Samples: the 22 dB was the oracle dropping voice frames; after that fix native is 6 dB over, not under ([native-vs-lle-full-sound](native-vs-lle-full-sound.md) section 8). Not re-measured.
- Organ: -10.5 dB on the 7 programs with audible air, not looked at here.

## 6. Also seen

The bare PURE sine and triangle are 8 dB louder against the saw natively than in the LLE (LLE: sine +3.9, triangle +2.1 dB against the saw, as the ideal waves). That is the oscillator level rows, not this switch ([synth-census-1224-regressions](synth-census-1224-regressions.md)).

## Implications

- Opt-in: `--synth-osc-stage-rate` (`SynthLayer::fw_osc_stage_rate`). The default is unchanged (D22); making it the default brightens every saw and pulse program and is the owner's decision.

## Follow-ups

- The SHAPE, SYNC, SUB, SUPER and FM stages also take an increment: check which one each gets, one wave at a time.
- A hardware recording of a high bare saw would settle the knee on the instrument.

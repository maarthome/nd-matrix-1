# The full emulation applies no per-type or per-wave cutoff factor

- **Checked:** 2026-12-23, OS v1.66.
- **Sources (local, never committed):** `lle_engine_run` main output and `ns4 render-patch` of one synth layer program with only the listed fields changed: filter envelope amount 0, keyboard tracking 0, drive 0, Unison off, amp decay Hold, key 36, velocity 100.
- **Question:** the default engine multiplies the cutoff by fitted per-wave and per-type factors (audit G07, [synth-fast-engine-audit](synth-fast-engine-audit.md)). Does the chip?

Each figure is the harmonics below 5 kHz (0.1 s Hann window) minus the same program with the filter off, native minus emulation, in dB rms. Harmonics the emulation has more than 40 dB down are left out.

## 1. Filter types (odd harmonics of a PURE square; cutoff knobs 59, 75, 91, resonance 0 and 0.5)

| Filter | default | `--synth-filter-law 1.0` | with `--synth-knob-words` too |
|---|---|---|---|
| LP12 | 1.3 to 3.3 | 0.2 to 1.0 | 0.1 to 0.7 |
| LP24 | 3.5 to 7.0 | 0.4 to 1.6 | 0.2 to 1.5 |
| HighPass | 1.1 to 4.6 | 0.4 to 0.9 | 0.4 to 0.5 |
| BandPass | 1.7 to 3.6 | 0.5 to 1.3 | 0.5 to 1.3 |
| Ladder24 (also `--synth-filter-drive`) | 4.0 to 11.1 | 2.8 to 13.0 without drive | 1.7 to 7.1 |

The two LP24 values above 1 dB are both at cutoff knob 59.

## 2. Waves (LP24, resonance 0, cutoff knobs 59 and 75, the program saved with each analog category)

| Category, wave | default | `--synth-filter-law 1.0 --synth-knob-words` |
|---|---|---|
| 0, 2 (saw) | 3.9 / 5.3 | 0.1 / 0.1 |
| 1, 0 | 0.1 / 1.2 | 0.1 / 0.1 |
| 5, 0 | 14.0 / 12.2 | 0.0 / 0.3 |
| 6, 0 | 13.3 / 12.9 | 0.1 / 0.3 |

Categories 0 (wave 0), 2, 3, 4 had one or two harmonics to compare and are not listed; none differs by more than 1.8 dB by default.

## 3. Levels: filter gain and oscillator rows (bean `ns4-85lr`)

Level of the filtered note over the filter-off note, native minus emulation, mean dB over the harmonics of section 1:

| Filter | `--synth-filter-law 1.0 --synth-knob-words` | plus `--synth-filter-gain` |
|---|---|---|
| LP12 | -0.1 to +0.1 | +4.5 to +4.8 |
| LP24 | -0.1 to +0.9 | +5.2 to +6.2 |
| HighPass | -0.1 to +0.1 | +3.6 to +3.8 |
| BandPass | +0.1 to +1.2 | +0.1 to +1.2 |

Filter off, RMS of 0.1 s relative to the saw (category 0, wave 2), native minus emulation in dB, one row per analog category and wave:

| | 0,0 | 1,0 | 2,0 | 3,0 | 4,0 | 5,0 | 6,0 |
|---|---:|---:|---:|---:|---:|---:|---:|
| default | +7.9 | +8.0 | +11.0 | +3.5 | +1.9 | +4.8 | +2.9 |
| `--synth-p coupled` (`--synth-oracle` gives the same) | -0.1 | -0.0 | +3.1 | +3.0 | +1.9 | +0.3 | +3.9 |

The saw itself is 9.1 dB louder natively than the emulation on every variant (a global scale, not compared further).

- **Filter gain (VERIFIED, run):** the chip has no per-type gain beyond its stage. `--synth-filter-gain` should not be flipped.
- **Rows (EMPIRICAL, one note, one wave per category):** `--synth-p coupled` is much closer than the default on five of seven waves; 2,0, 3,0 and 6,0 stay 3 to 4 dB high.

## Findings

- **No factor (VERIFIED, run):** one unit of 1.0 on the chip's knob word matches LP12, LP24, HighPass and BandPass on every wave measured. The default factors make the cutoff differ from the emulation, up to about 12 dB of level on categories 5 and 6.
- The switches already exist: `--synth-filter-law 1.0` (which also takes the chip's resonance position) and `--synth-knob-words`. No engine change.
- **Ladder24 is not covered.** Its resonance peak in the emulation is much stronger than the native one (knob 75, resonance 0.5: +13 dB at the 5th harmonic against -0.3).
- Hardware clips disagree: D363 and `audio-remaining` row 13 record that one factor near 1.0 scores worse on the committed clips than the fitted factors. That is not explained here.

Command: `lle_engine_run` with the options of [synth-filter-t3](synth-filter-t3.md) section 5; `ns4 render-patch --note 36 --velocity 100 --frames 14400 --hold 14400` plus the switches in the column.

## Implications

- For a firmware-true default: `--synth-filter-law 1.0 --synth-knob-words` on the four filter types above.

## Follow-ups

- The Ladder24 stage against the emulation, as was done for the LP+HP stage.
- Envelope, keyboard tracking and harmonics above 5 kHz are not compared.

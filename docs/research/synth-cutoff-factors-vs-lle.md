# The full emulation applies no per-type or per-wave cutoff factor

- **Checked:** 2026-12-23, OS v1.66.
- **Sources (local, never committed):** `lle_engine_run` main output and `ns4 render-patch` of one synth layer program with only the listed fields changed: filter envelope amount 0, keyboard tracking 0, drive 0, Unison off, amp decay Hold, key 36, velocity 100.
- **Program and commands (local, not in git):** a one layer PURE square program (analog category 0, wave 3 unless a row says otherwise), saved per case with `ns4 convert`. `<world>` holds the chip images and an EEPROM with the program (`build_world` of `tools/lle_full_census.py`):

```bash
NS4_LLE_FIR_ACCEL=1 cargo run --release -p nord-tools --bin lle_engine_run -- --dir <world> --wav lle.wav \
  --runs 1 --ticks 8000 --keep-boot-ports --volume 127 --note-on 1500:36:100 --note-off 60000:36 \
  --fx-reverb off --fx-routing firmware --master-clock
cargo run --release -p nord-core --bin ns4 -- render-patch program.ns4p --wav native.wav \
  --note 36 --velocity 100 --frames 14400 --hold 14400   # plus the switches of the column
```

- **Question:** the default engine multiplies the cutoff by fitted per-wave and per-type factors (audit G07, [synth-fast-engine-audit](synth-fast-engine-audit.md)). Does the chip?

Each figure is the harmonics below 5 kHz (0.1 s Hann window) minus the same program with the filter off, native minus emulation, in dB rms. Harmonics the emulation has more than 40 dB down are left out.

## 1. Filter types (odd harmonics of a PURE square; cutoff knobs 59, 75, 91, resonance 0 and 0.5)

| Filter | default | `--synth-filter-law 1.0` | with `--synth-knob-words` too |
|---|---|---|---|
| LP12 | 1.3 to 3.3 | 0.2 to 1.0 | 0.1 to 0.7 |
| LP24 | 3.5 to 7.0 | 0.4 to 1.6 | 0.2 to 1.5 |
| HighPass | 1.1 to 4.6 | 0.4 to 0.9 | 0.4 to 0.5 |
| BandPass | 1.7 to 3.6 | 0.5 to 1.3 | 0.5 to 1.3 |

The two LP24 values above 1 dB are both at cutoff knob 59.

Ladder24, same cases: default 5.1 to 16.5; `--synth-filter-law 1.0` 2.8 to 13.0; with `--synth-knob-words --synth-filter-drive` as well 1.7 to 7.1 (the chip runs its Ladder24 drive stage at Drive 0, so the last figure is the closest comparison).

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

- **Filter gain (EMPIRICAL, run; LP12, LP24, HighPass, BandPass only):** with the chip cutoff words no per-type gain is missing at the main output, and `--synth-filter-gain` adds one. D201 ([synth-filter-gain-by-type](synth-filter-gain-by-type.md)) read +4.65, +5.26 and +3.62 dB for LP12, LP24 and HighPass at the ORG core 2 stage against the native filter of that date. This run does not show that gap on the current engine; why the two differ is not traced. Ladder24 is not covered.
- **Rows (EMPIRICAL, one note, one wave per category):** `--synth-p coupled` is much closer than the default on four of the seven (0,0, 1,0, 2,0, 5,0); 3,0 and 4,0 change by 0.5 dB at most, and 6,0 is 1 dB worse. 2,0, 3,0 and 6,0 stay 3 to 4 dB high.
- **Clips:** `--synth-p coupled` renders as `--synth-oracle`, which fails the D22 bar on the committed hardware clips (bean `ns4-85lr`). This comparison is with the emulation only.

## Findings

- **No factor (EMPIRICAL, run):** one unit of 1.0 on the chip's knob word matches LP12, LP24, HighPass and BandPass on every wave measured. The default factors make the cutoff differ from the emulation, by 12.2 to 14.0 dB rms on categories 5 and 6.
- The switches already exist: `--synth-filter-law 1.0` (which also takes the chip's resonance position) and `--synth-knob-words`. No engine change.
- **Ladder24 is not covered.** Its resonance peak in the emulation is much stronger than the native one (knob 75, resonance 0.5: +13 dB at the 5th harmonic against -0.3).
- Hardware clips disagree: D121 ([synth-filter-links](synth-filter-links.md) s5) scores one factor of 1.015 worse on 12 committed clips (3.36 against 2.18 for the fitted factors). That is not explained here.

## Implications

- For a firmware-true default: `--synth-filter-law 1.0 --synth-knob-words` on the four filter types above.

## Follow-ups

- The Ladder24 stage against the emulation, as was done for the LP+HP stage.
- Envelope, keyboard tracking and harmonics above 5 kHz are not compared.

# Ladder24 output gain against resonance

- **Checked:** 2026-12-24, OS v1.66.
- **Sources (local, never committed):** the OS update file; `lle_engine_run` with `--probe` and `--wwatch` on PNO core 2, `sharc-disasm`, `ns4 render-patch`; the program and measurement of [synth-cutoff-factors-vs-lle](synth-cutoff-factors-vs-lle.md), cutoff knob 75.
- **Question:** section 4 of that note found the chip louder than the native ladder with resonance, and did not find where the level comes from.

## Findings

| Fact | Evidence |
|---|---|
| The Ladder24 stage writes a gain to `DM(0xC2954)` (store at pc `0x125556`) (VERIFIED, run) | `--wwatch pno2:0xC2954:2` |
| It follows the resonance only: not the cutoff (knobs 59, 75, 91, 115), and it reads 1.0 on LP12, LP24, HighPass and BandPass (VERIFIED, run) | `--probe pno2:0xC2950:8`, one run per setting |
| It equals the 129 word table at `DM(0xB0E11)` of the PNO core 2 image, read at the resonance position `128 knob / 127` with linear interpolation, within 0.002 at ten settings (VERIFIED, run) | the same probes against the image |
| The drive stage multiplies it into its output, after the saturator | disassembly of `0x24FA04..0x24FA60` |

## Port

Under the opt-in `--synth-filter-drive`, Ladder24 only, filter on: the drive output is multiplied by the table at the layer's resonance position (the smoothed one when the pass smoother runs). The table is read from the user's OS update file (`NS4_WAVE_TABLES`, `synth/fw_ladder_makeup.rs`); without the file the gain is 1. It is not in the repository (D128).

Emulation minus native, filtered over filter off, mean dB over the harmonics of section 4:

| Resonance knob | 0 | 16 | 32 | 48 | 64 | 79 | 95 | 127 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| without the file | -0.5 | +2.1 | +3.3 | +3.9 | +5.3 | +5.9 | +4.5 | -0.2 |
| with the file | -0.5 | -0.1 | -0.0 | +0.0 | +0.0 | -0.1 | -0.9 | **-2.2** |
| spread (std) with the file | 0.5 | 0.3 | 0.3 | 0.3 | 0.4 | 0.8 | 3.2 | 3.5 |

**Knob 127 gets worse in the mean** (-0.2 to -2.2 dB): the fundamental follows within 0.7 dB, but the resonance peak has another shape there and at knob 95, which this gain does not change.

## Reproduce

For each resonance knob, save the program with that value (`ns4 convert program.json --to-ns4p`), then:

```bash
NS4_LLE_FIR_ACCEL=1 cargo run --release -p nord-tools --bin lle_engine_run -- --dir <world> --wav lle.wav \
  --runs 1 --ticks 8000 --keep-boot-ports --volume 127 --note-on 1500:36:100 --note-off 60000:36 \
  --fx-reverb off --fx-routing firmware --master-clock
NS4_WAVE_TABLES=<update file> cargo run --release -p nord-core --bin ns4 -- render-patch program.ns4p --wav native.wav \
  --note 36 --velocity 100 --frames 14400 --hold 14400 --synth-knob-words --synth-filter-law 1.0 --synth-filter-drive
```

Do the same with the filter off, and take both measurements as described in that note: harmonic `k` at `k * 69.30 Hz`, filtered minus filter off, emulation minus native, mean over the harmonics below 5 kHz that the emulation has above -40 dB.

## Implications

- With `--synth-filter-law 1.0 --synth-knob-words --synth-filter-drive` and the update file, Ladder24 follows the emulation up to resonance knob 79.

## Follow-ups

- The peak shape above knob 79.
- One program, one note, one velocity; no hardware recording.

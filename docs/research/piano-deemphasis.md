# The de-emphasis of the piano sounds

- **Checked date:** 2026-12-24.
- **Sources (local, never committed):** OS v1.66 ARM image under the unicorn harness, the 38 `.npno` files of the factory bank. Nothing was checked on hardware and no audio was compared.
- **Question:** [piano-timbre-gain](piano-timbre-gain.md) s7.1 left section 0 of the layer filter open: a ROM row chosen by `[obj + 0x64]`. Who chooses it?

## Result

| Item | Result | Tag |
|---|---|---|
| Source of the row | header byte `0xB5` of the `.npno`: equal to `[obj + 0x64]` on 38 of 38 files, and the core follows a patched byte (0 and 2 on Velvet Grand) | VERIFIED (run) |
| When it is sent | at the sound select, with the timbre off (mode 0): the five words of section 0, `b0, 0, a1, 0, -0` | VERIFIED (run) |
| Edits and pedals | no piano edit id `0x150..0x19D`, `0xD8`, `0xE7`, `0xB4`, `0x1A7` (values 1, 2) nor CC64 / 66 / 67 changes it (Velvet Grand, Clavinet) | EMPIRICAL (one-off run) |
| Row 0 | unity: Clavinet D6, the three harpsichords, Ballad EP1, DigiGrand 1, Hybrid EP | VERIFIED (run) |
| Row 1 | `b0 = 0x3EBACD9F` (0.3649), `a1 = 0x3F229931` (0.6351): grands, uprights, EGrand, DigiGrand 2, DX, Vibraphone, Wurlitzer 2 | VERIFIED (run) |
| Row 2 | `b0 = 0x3E86CB53` (0.2633), `a1 = 0x3F3C9A56` (0.7367): EP1 to EP9, Wurlitzer 1, Marimba | VERIFIED (run) |
| Shape | one pole low-pass, unity at DC, about -3 dB at 3 kHz (row 1) and 2 kHz (row 2) at 43,402 Hz | ASSUMED: the word order of s7.2 |

Read as a de-emphasis of sample data stored with its highs raised, as the SY does per stroke for `.nsmp4` samples ([sample-deemphasis](sample-deemphasis.md)). That reading of the intent is ASSUMED; the words and when they are sent are not.

## Port

Default on (`PianoLayer::firmware_deemphasis`, opt-out `--legacy-piano-deemphasis`, covered by `--legacy-all`, `piano/deemphasis.rs`; old `--firmware-piano-deemphasis` stays accepted): the sum of a layer's sample voices runs through the row of its sound, moved to the host rate by the all-pass substitution of the timbre filter. The modelled pedal noise is added after it. It needs no OS file.

## LLE verification (2026-12-29)

With the SMP IIR accelerator on by default in `lle_engine_run` (`ns4-iir1`, `ns4-pps8`), `tools/piano_deemphasis_lle.py` checks both that the firmware itself writes section 0 and how native renders compare against the LLE with no injected messages, poked coefficients, or harness shortcuts.

### Firmware reaches the filter (`probe`)

`--probe smp:0xB2073:5 --probe smp:0xB20C7:5 --wwatch smp:0xB2073:5` on `lle_engine_run --fx-routing firmware`:

| Program | `.npno` | Byte `0xB5` | `pc 0x1c05ea` stores | Section 0 L (`0xB2073`) and R (`0xB20C7`) |
|---|---|---:|---:|---|
| Astoria Grand | Astoria Grand Lrg 6.1 | 1 | 20 | `3ebacd9f 00000000 3f229931 00000000 80000000` (match) |
| Velvet Grand | Velvet Grand Med 6.1 | 1 | 20 | `3ebacd9f 00000000 3f229931 00000000 80000000` (match) |
| Felt Upright | Felt Upright Lrg 6.2 | 1 | 20 | `3ebacd9f 00000000 3f229931 00000000 80000000` (match) |
| Classic Wurly | Wurlitzer 1  6.3 | 2 | 30 | `3e86cb53 00000000 3f3c9a56 00000000 80000000` (match) |
| French Harpsi | French Harpsi 1D  6.1 | 0 | 10 | `3f800000 00000000 00000000 00000000 00000000` (match) |
| Classic Wah Clav | Clavinet D6  6.1 | 0 | 20 | `3f800000 00000000 00000000 00000000 00000000` (match) |

All 6/6 factory programs match header byte `0xB5` on both channels, written by the SMP firmware itself (`pc 0x1c05ea`). Tag: VERIFIED (full-machine run, no shortcuts).

### Native vs LLE audio comparison (`compare`, note 60, dry vs `--fx-reverb off`)

Data: [piano-deemphasis-lle.csv](data/piano-deemphasis-lle.csv). Colour gap is `max - min` across four level-aligned held bands (low 60..500, mid 500..2000, high 2000..6000, air 6000..12000 Hz).

| Program | Row | Vel | Off colour (dB) | On colour (dB) | Delta (dB) | Off air (dB) | On air (dB) |
|---|---:|---:|---:|---:|---:|---:|---:|
| Astoria Grand | 1 | 40 | 9.86 | 4.49 | -5.37 | +10.41 | +3.16 |
| Astoria Grand | 1 | 80 | 12.94 | 11.88 | -1.07 | +11.15 | +4.33 |
| Astoria Grand | 1 | 110 | 14.89 | 8.82 | -6.06 | +15.34 | +9.26 |
| Velvet Grand | 1 | 40 | 22.90 | 21.78 | -1.12 | +9.44 | +2.18 |
| Velvet Grand | 1 | 80 | 18.69 | 17.59 | -1.11 | +11.21 | +4.72 |
| Velvet Grand | 1 | 110 | 10.94 | 6.52 | -4.43 | +11.75 | +5.46 |
| Felt Upright | 1 | 40 | 8.19 | 2.93 | -5.26 | +9.23 | +2.12 |
| Felt Upright | 1 | 80 | 7.24 | 6.46 | -0.78 | +8.04 | +0.73 |
| Felt Upright | 1 | 110 | 7.08 | 3.29 | -3.78 | +8.19 | +1.08 |
| French Harpsi | 0 | 40/80/110 | 2.43 | 2.43 | +0.00 | +0.29 | +0.29 |
| Classic Wurly (no fw timbre) | 2 | 40 | 3.98 | 10.36 | +6.38 | +3.24 | -7.99 |
| Classic Wurly (no fw timbre) | 2 | 80 | 5.68 | 9.03 | +3.34 | +4.92 | -6.36 |
| Classic Wurly (no fw timbre) | 2 | 110 | 6.78 | 10.91 | +4.13 | +3.82 | -4.98 |
| Classic Wurly (`--firmware-piano-timbre`) | 2 | 40 | 10.07 | 8.19 | -1.88 | +9.74 | -0.65 |
| Classic Wurly (`--firmware-piano-timbre`) | 2 | 80 | 10.85 | 8.72 | -2.13 | +11.14 | +0.79 |
| Classic Wurly (`--firmware-piano-timbre`) | 2 | 110 | 9.41 | 2.37 | -7.04 | +10.64 | +2.45 |

`Classic Wurly` has `kEq = 3` (section 1 Electric Bright boost in the firmware). Without `--firmware-piano-timbre`, native substitutes an assumed Bright contour that under-boosts the highs, so adding row 2 de-emphasis alone over-darkens air. With `--firmware-piano-timbre`, row 2 de-emphasis improves all 3 velocities (-1.88 to -7.04 dB colour gap, +9.74..+11.14 dB air down to -0.65..+2.45 dB). Thus **12/12** filtered cases improve when paired with the matching timbre filter, and **3/3** row 0 controls are unchanged.

## Reproduce

```bash
uv run --with unicorn python tools/arm_piano_deemphasis.py \
    target/fw_unpacked/bank0_CODE.bin target/fw_unpacked/bank0_SRAM.bin --cache target/keydown.snap \
    --ns4b "<backup>.ns4b"
uv run python tools/piano_deemphasis_lle.py probe \
    --backup "<backup>.ns4b" --lle-dir DIR --bin-dir target/release --work W
uv run python tools/piano_deemphasis_lle.py compare \
    --backup "<backup>.ns4b" --lle-dir DIR --bin-dir target/release --work W \
    --out docs/research/data/piano-deemphasis-lle.csv
```

## Implications

- 31 of the 38 factory sounds have row 1 or 2; 315 piano layers in 280 factory programs play one (test `factory_program_census_of_the_rows`).
- Default renders are now darker on those 280 programs, matching the firmware path. Use `--legacy-piano-deemphasis` (or `--legacy-all`) to restore the previous unfiltered sound.

## Follow-ups

- Compare a default and a legacy render of one grand note with a hardware recording.
- Re-read the piano brightness notes that measured the default as too bright with this filter in mind.
- Programs with non-zero `kEq` (such as `Classic Wurly`) still need `--firmware-piano-timbre` to match section 1 of the firmware filter.

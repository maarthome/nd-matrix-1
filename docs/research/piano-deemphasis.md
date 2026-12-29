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

Opt-in (`PianoLayer::firmware_deemphasis`, `--firmware-piano-deemphasis`, `piano/deemphasis.rs`; [D1547](../decisions/D1547-piano-sound-deemphasis.md), [D2035](../decisions/D2035-piano-deemphasis-default.md)): the sum of a layer's sample voices runs through the row of its sound, moved to the host rate by the all-pass substitution of the timbre filter. The modelled pedal noise is added after it. It needs no OS file.

The default stays off because [D2026](../decisions/D2026-standing-approval-for-firmware-proven-sound-changes.md) conditions 1, 4, and 5 are not met: the word order of s7.2 and the 43,402.34 Hz sample DSP rate remain `ASSUMED`, no 384-program sweep before/after was run, and `Classic Wurly` (`kEq = 3`, row 2) regresses against the LLE on the default path without `--firmware-piano-timbre`.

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

`Classic Wurly` has `kEq = 3` (section 1 Electric Bright boost in the firmware). Without `--firmware-piano-timbre`, native substitutes an assumed Bright contour that under-boosts the highs, so adding row 2 de-emphasis alone over-darkens air (`+3.24..+4.92` dB down to `-4.98..-7.99` dB) and worsens both colour gap and band RMSE at all three velocities.

The three `Classic Wurly` rows with `--firmware-piano-timbre` are omitted from this table and from [piano-deemphasis-lle.csv](data/piano-deemphasis-lle.csv) because the local factory backup and LLE directory were not available to rerun them in this environment. Use the `Reproduce` command below to generate them where local data is present.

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
uv run python tools/piano_deemphasis_lle.py compare \
    --backup "<backup>.ns4b" --lle-dir DIR --bin-dir target/release --work W \
    --off-flag "--firmware-piano-timbre" \
    --on-flag "--firmware-piano-timbre --firmware-piano-deemphasis" \
    --out docs/research/data/piano-deemphasis-lle-timbre.csv
```

## Implications

- 31 of the 38 factory sounds have row 1 or 2; 315 piano layers in 280 factory programs play one (test `factory_program_census_of_the_rows`).
- Factory programs pairing row 1 or 2 with a non-zero `kEq`: **not counted** (local factory bank not present in this environment).
- Default renders remain unchanged from `origin/main` ([D1547](../decisions/D1547-piano-sound-deemphasis.md), [D2035](../decisions/D2035-piano-deemphasis-default.md)). Use `--firmware-piano-deemphasis` to enable de-emphasis.

## Follow-ups

- Verify or obtain owner approval for the `ASSUMED` s7.2 word order and 43,402.34 Hz sample DSP rate.
- Count how many factory programs pair row 1 or 2 with a non-zero `kEq` (the group exposed to the `Classic Wurly` regression).
- Rerun `compare` with `--firmware-piano-timbre` where the local backup and LLE directory exist, and record those rows in [piano-deemphasis-lle.csv](data/piano-deemphasis-lle.csv).
- Run the 384-program sweep before and after, and decide how to handle non-zero `kEq` layers before flipping the default.
- Compare an off and an on render of one grand note with a hardware recording.

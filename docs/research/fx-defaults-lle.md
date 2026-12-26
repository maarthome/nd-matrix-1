# FX chain defaults against the booted firmware (bean ns4-3o4j, OQ34)

- **Checked:** 2026-12-26, OS v1.66.
- **Sources (local, never committed):** `bank0_CODE.bin`, `bank0_SRAM.bin`, the FX, PNO and ORG loader images, the ARM boot harness, `tools/arm_fx_defaults.py`. Derived data committed: [data/fx-defaults-lle.csv](data/fx-defaults-lle.csv) (counts only).
- **Question:** do the eight chain words of `fw_defaults_table.rs` agree with the state of the running firmware, with no program loaded?

## 1. Result

| Side | Check | Result | Tag |
|---|---|---|---|
| ARM | value cell of each of the 8 ids in each of the 12 FX units, after the boot | 96 of 96 hold the table default | VERIFIED (run) |
| DSP | the default dispatched through the unit, against the word the boot pushed to the same address | 4 of the 8 ids have boot words: all equal, none differ | VERIFIED (run), partial |
| DSP | the other 4 ids | the boot pushes no word, so there is nothing to compare | open |

| Chain word | Edit id | Boot words equal / differ (all units, `q16`) |
|---|---|---|
| `mod1_amount` | `kFx1Amt` 64 | 12 / 0 |
| `eq_mid_freq_hz` | `kAmpMidFreq` 64 | 36 / 0 |
| `delay_mix` | `kDlyMix` 64 | 4 / 0 (organ unit 3 only) |
| `delay_feedback` | `kDlyFbkAmt` 64 | 36 / 0 |
| `mod2_amount` | `kFx2Amt` 64 | no boot word |
| `comp_amount` | `kCmpAmt` 95 | no boot word |
| `delay_time_ms` | `kDlyRateClkDiv` 11008 | no boot word |
| `reverb_mix` | `kRvbAmt` 38 | no boot word |

No program record is stored in the harness EEPROM, so this is the start state. The eight words are already the engine defaults (D308, D410). **No default changes.**

## 2. What the run does not show

- The boot words equal the dispatch of the value read as Q16.16 (`v << 16`). The cells themselves read `v` as a plain integer after the boot ([fx-contexts](fx-contexts.md) s2). The code path that pushes at boot is not traced.
- Four ids get no boot word. Turning their effect on does not push them either: `kFx1Enable`, `kFx2Enable`, `kCmpEnable` and `kDlyEnable` send nothing in the harness, `kRvbEnable` sends the reverb table and no amount (the stage pump is gated, [fx-enable-gating](fx-enable-gating.md)).
- Where the boot pushed nothing, the CSV compares with the loader image. A difference there is expected for an effect that is off (the image holds placeholders) and is not a disagreement.
- No audio was rendered. A hardware init patch or a Cathedral tail clip is still missing (OQ34).

## 3. Vox A:84

The +1.13 of the parity audit was measured while the flag rewrote the saved FX settings of a loaded program ([fx-defaults-reset-split](fx-defaults-reset-split.md)). The flag now changes 0 of 384 factory programs, and the firmware start state applies only to a layer with no program. So the regression cannot occur in the current engine. Which of the seven words moved the old score is not established and no longer matters for a default.

## Reproduce

```bash
uv run --with unicorn --with capstone python tools/arm_fx_defaults.py \
    target/fw_unpacked/bank0_CODE.bin target/fw_unpacked/bank0_SRAM.bin \
    --csv docs/research/data/fx-defaults-lle.csv
```

## Follow-ups

1. Find the ARM path that writes an effect's amount when the stage pump installs it.

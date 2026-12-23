# Mod 2 variations that the port built from their base type (`FLANG` 3, `VIBE` 7)

- **Checked:** 2026-12-23
- **Sources (local, never committed):** OS v1.66 ARM images (`target/fw_unpacked/`), the settled ARM snapshot, the FX and PNO flat SRAM images (`tools/ns4_dsp_ldr.py --sram`) and boot scripts (`tools/arm_bulk_tables.py capture`), `sharc-fxlive`. Tool: `tools/fx_mod2_variation.py`. Builds on [fx-mod2-types](fx-mod2-types.md) s7.1 and s8.2.
- **Question:** which words do the variations play where the port took them from the base type?

## 1. Why the port had it wrong

The ARM sends a word only when it differs from its own copy of the DSP context. A capture of a variation therefore shows the difference from the previous state, not the word set of the type. The port read the words a capture did not show as "kept from the base type". They were the words of the image row or the boot, which already held the variation's values.

## 2. What the firmware holds

`python tools/fx_mod2_variation.py words`: image row, boot messages, then the ARM messages of a `kFx2Type` change, on the organ (unit 3), piano (4) and synth (0) units. Each variation is entered from power on, from its base type, and from the base type by way of `PHAS`. All 18 cases match (VERIFIED).

| Type | Offsets from `I1` | Firmware | Port without the switch |
|---|---|---|---|
| 3 `FLANG` variation | `c[-3]` | 0 | 1 (from type 2) |
| 7 `VIBE` variation | `c[-9]`, `c[-8]` | 1.0 | the type 6 coefficients |
| | `c[-21]`, `c[-20]`, `c[-19]`, `c[-18]`, `c[-13]`, `c[-12]` | 0 | the type 6 coefficients |

Units differ in the type 6 words (the synth unit has its own set), not in these.

**Leftover state.** With `c[-9] = c[-8] = 1` the direct section is `y = x + s; s' = -s`: a value left in `s` by type 6 rings at half the frame rate for ever (0.078 peak after half a second of silence in the port). A switch from 6 sends only the context words above (ARM harness, organ, piano and synth), none of them a state word, so the hardware may keep the value (not measured). The port clears `c[-7]` and `c[-6]` when it enters the variation: a deliberate difference.

`ENS` 9 and `SPIN` 11 were not checked word by word here: the port's type 9 and 11 tables already carry the words the base type changes (`c[16]` of `ENS`, the second voice of `SPIN`).

## 3. What it sounds like

| | Base type | Variation |
|---|---|---|
| `FLANG` | the right channel has its own LFO phase (`c[-3]` selects it in the routine) | one phase: mono input stays mono |
| `VIBE` (depth 0, 43,402.34 Hz) | comb: -6.8 dB at 800 Hz, the delayed copy at 300 frames mixed in | flat within 0.05 dB from 200 Hz to 12 kHz, delayed copy silent |

The manual says the same of the Flanger: VARIATION is the mono version (p.50). `VIBE` has one LFO for both types.

## 4. Oracle

`python tools/fx_mod2_variation.py null`: the port's stage installed in `sharc-fxlive`, 8,000 passes of noise after 3,000 of silence, rate and amount 64. The `FLANG` port nulls at -65 dB on both types ([fx-mod-call-rate](fx-mod-call-rate.md) s3).

| Oracle words | Port | Null |
|---|---|---|
| type 2 | type 2 (control) | -65.2 dB |
| variation 3 | type 3, `--fx-mod2-variation-words` | -65.1 dB |
| variation 3 | type 3, switch off | -1.9 dB |
| type 6 | type 6 (control) | -120.5 dB |
| variation 7 | type 7, `--fx-mod2-variation-words` | -120.6 dB |
| variation 7 | type 7, switch off | -9.2 dB |

## 5. Port

`FirmwareFx::mod2_variation_words` (`--fx-mod2-variation-words`), default off. `FwVibeStage::set_variation` writes the eight `VIBE` words for type 7 and the type 6 words otherwise; `FwLawStage::set_variation_words` writes `c[-3]` for type 3. Filter states are kept. No new firmware table: the words are 1.0 and 0.

## Implications

- `FLANG` variation and `VIBE` variation programs play something else than the firmware until the switch is on (`VIBE` variation: 32 factory programs, `FLANG` variation: 4, [fx-mod-call-rate](fx-mod-call-rate.md) s5).
- Any other word read as "inherited" from a capture of changed words needs the same check: enter the type from power on and from another module.

## Follow-ups

- A hardware clip of a `VIBE` or `FLANG` variation program to decide the default.
- No LLE render: the LLE does not install a program's Mod 2 stage on recall (OQ68).

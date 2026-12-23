# Synth filter cutoff: what is still empirical in the default path, and the firmware path as one switch

- **Checked:** 2026-12-23
- **Sources (local, never committed):** full LLE machine (`lle_engine_run`, ARM plus DSP images of OS v1.66), `crates/nord-core/src/synth/{strip_map,p_table,p_type,fw_knob_words,fw_cutoff_env}.rs`, factory bank. Committed data is derived numbers only: [data/synth-fw-cutoff-lle.csv](data/synth-fw-cutoff-lle.csv).
- **Question:** which parts of the default cutoff path (knob, cutoff word, envelope amount, coefficient) are not from the firmware, per filter type, and does the firmware path agree with the LLE?

## 1. Default strip chain, stage by stage

| Stage | Default | Tag | Firmware |
|---|---|---|---|
| Knob to Hz | panel display table | VERIFIED as a display | corner `13.75 Hz * 2^(knob / 12)`, which is that display (s3) |
| Hz to cutoff word and back | inverse of the **idle** ramp (`strip_map.rs`), saturates at 10.9 kHz | ASSUMED | ARM writes `(knob - 52) << 24`; no round trip (D490) |
| Factor per waveform row | `p_table.rs` `cutoff_scale` | EMPIRICAL | no such word found |
| Factor per filter type | `p_type.rs` | EMPIRICAL | no such word ([synth-filter-links](synth-filter-links.md) s1) |
| Envelope amount | `2^(amount * 8 * level)` octaves | EMPIRICAL | 1 semitone per knob step, 127 at full amount (D200, D236) |
| LFO on cutoff | `128 amount lfo` semitones | depth VERIFIED (D207) | same |
| Key tracking | 0, 1/3, 2/3, 1 semitone per semitone from note 60 | VERIFIED (D102) | same |
| Resonance to table position | `knob / 127`, smoothed | VERIFIED (D317) | same |
| Envelope rate tables | stale sweep | stale (D210) | `--synth-settled-rates` |

Per filter type:

| Type | Stage run | Fitted type factor | SUPER wave 0 total | Still open beside the factor |
|---|---|---|---|---|
| LP12 | `Lp2` | 1.4 | 0.45 x 1.4 = 0.63 | |
| LP24 | `Lp4` | 1.0 | 0.45 x 4.4 = 1.98 | `Lp4` as the hardware 24 dB stage |
| Ladder24 | `Ladder` (default ladder law) | dropped by the ladder law | 0.45 | stage rate against the host rate (D337) |
| BP | `Bp4` | 1.4 | 0.63 | |
| HP | `Hp4` | 1.0 | 0.45 | |

Row factors (`cutoff_scale`): saw 0.85, pulse 0.85 (ASSUMED from saw), SHAPE 1.75, SHAPE SINE 3.0, MULTI 2.0, SUPER wave 0 0.45, SUPER 1 to 4 2.2, noise 1.0. Total factor on the display Hz ranges from 0.63 (SUPER wave 0, LP12) to 4.2 (SHAPE SINE, LP12).

## 2. The switch

`--synth-fw-cutoff` (`SynthLayer::fw_cutoff`, default off), strip chain only:

1. static corner from the firmware word of the stored knob, unclipped on the static term (`fw_cutoff_ratio`), `R` clipped at 1.99 after the whole product;
2. envelope in semitones (`fw_env_cutoff_hz`), LFO in semitones on top of the word, key tracking unchanged;
3. row, type and SUPER LP24 factors at 1.

It does not change envelope times: `--synth-settled-rates` stays a separate switch. Stage models, resonance and P gain stay as they are.

## 3. LLE check

Full machine, note 60, the common cutoff word `DM(0xE02E9)` and strip word 3 set by `--dsp-message` to `(knob - 52) << 24` on ORG and PNO core 2, `R` read at `DM(0xC2925)` after the key on; `fc = 2F atan(R) / pi` with `2F = 86,804.69 Hz`.

| Knob | `R` | LLE corner (Hz) | `13.75 * 2^(knob / 12)` |
|---|---|---|---|
| 28 | 0.002508 | 69.3 | 69.3 |
| 52 | 0.010032 | 277.2 | 277.2 |
| 80 | 0.050597 | 1396.8 | 1396.9 |
| 104 | 0.205019 | 5587.4 | 5587.7 |
| 116 | 0.428029 | 11174.8 | 11175.3 |

Both chips give the same words; error -0.1 cent. Test `the_fw_cutoff_base_equals_the_lle_corner`. The LLE run checks the **static** corner only; the envelope, LFO and key terms rest on the ORG core 2 oracle rows of D102, D200, D207 and D236.

Reproduce (one knob; `WORD` is `(knob - 52) << 24`):

```bash
target/release/lle_engine_run --dir IMG --runs 1 --ticks 9000 --master-clock --synth-tap \
  --note-on 4000:60:100 \
  --dsp-message 3000:2:1:0x28B80BA4:WORD --dsp-message 3000:2:1:0x28B8000C:WORD \
  --dsp-message 3000:2:2:0x28B80BA4:WORD --dsp-message 3000:2:2:0x28B8000C:WORD \
  --probe org2:0xC2925:1 --probe pno2:0xC2925:1
```

## 4. Hardware clips (not run here)

The audio of the 17 validation clips is not in this container, so the D22 guard has **no numbers** for the switch and it stays opt-in. The variants `fw-cutoff`, `settled` and `fw-cutoff+settled` are in [data/synth_validation.json](data/synth_validation.json) (`ag_synth` keys `fw_cutoff`, `settled`):

```bash
python tools/synth_validate.py run --video PartA.webm --backup factory.ns4b --workdir W --ag-dir DIR \
  --variants strip+st+tbl+kl,fw-cutoff,settled,fw-cutoff+settled --out fw_cutoff_guard.json
python tools/synth_validate.py summary fw_cutoff_guard.json
```

## 5. Factory bank

`program_sweep`, 384 programs, `default` render, with and without the switch: 217 programs change, no NaN, no Inf, no program goes silent. RMS moves by more than 0.01 dB on 185: -12.49 to +9.77 dB, mean +0.11. Largest: Unclocked Pad -12.5, Mirror Image Pad -5.6, PineScape Synth -4.6, Daft Lead +5.0, Short Chords +9.8. Clipped samples go up on three programs: Digi Heaven 11 to 14, Ice Pad 0 to 1, Lush Synth Str 0 to 34 (of 96,000 frames). These are level changes, not clip scores: they say the switch is audible, not that it is closer to the hardware.

## Implications

- The firmware path is complete as a switch; a default flip waits on the clip numbers and the owner (D22).
- The fitted factors are not explained: if the clips get worse with the switch, the difference is outside the cutoff word (stage gains, oscillator spectrum, envelope times), and fitting the factors again would not be evidence.

## Follow-ups

- Run the guard of s4.
- LLE check of envelope, LFO and key terms on the full machine.

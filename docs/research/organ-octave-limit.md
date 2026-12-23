# Organ Octave Shift limit by key zone

- **Checked:** 2026-12-23
- **Sources (local, never committed):** OS v1.66 `bank0_CODE.bin` / `bank0_SRAM.bin` in the Unicorn harness, the OS v1.66 DSP images (LLE), factory bank `Nord Stage 4 Factory Restore RevK v1.66.ns4b`. Numbers only (D20, D128).
- **Question:** OQ95: which ARM rule limits the organ Octave Shift by keyboard zone?

Tags follow `.agents/rules/provenance-in-code.md`.

## 1. Rule

`0xC010AA00` (layer store) reads `Edt_Org_kOctaveShift` at the program load and passes it to `0xC01B0F6C(split, code, octave, kind, class)`. The result is what the layer plays:

`played = clamp(stored, -((lower - 9) / 12), (120 - upper) / 12)`

`lower` / `upper` are the keys of the layer's zone ([zone-key-ranges](zone-key-ranges.md)), integer division.

| Zone | Keys | Limits |
|---|---|---|
| no split | 21..108 | -1..+1 |
| below a middle split (C4) | 21..59 | -1..+5 |
| above it | 60..108 | -4..+1 |

| Item | Result | Status |
|---|---|---|
| Model against the ARM function, every split state (8 masks x 11^3 positions x 12 codes), both limits, classes 0 and 2 | 512,352 calls, 0 mismatches (`tools/arm_octave_limit.py --check`) | VERIFIED (run) |
| Rust port against the model | digest `0x2D941720E3F865DB` (`engine/zone_octave.rs`) | VERIFIED (test) |
| Organ stores pass `kind` 0, class 0; `B3 Dual Samba` gets +2 for layer A (code 0) and +1 for layer B (code 6) | code hook during the program load | VERIFIED (run) |
| Class 2 is one step wider on each side | same function | VERIFIED (run); that the synth passes class 2 is ASSUMED (it matches [synth-octave-limit](synth-octave-limit.md)) |

## 2. Native against the LLE

`B3 Dual Samba`, organ only, effects off, rotary as programmed, velocity 100. Dry third-octave colour gap (`tools/lle_census_audio.py`), mean absolute dB. The oracle script must carry the note (`run_oracle(..., script=...)`; its default is note 60).

| Note | Default | `--organ-octave-limit` | B3 options | B3 options and limit |
|---|---:|---:|---:|---:|
| 48 (lower zone, not limited) | 8.9 | 8.9 | 6.6 | 6.6 |
| 60 (upper zone) | 19.7 | **8.2** | 20.3 | **8.5** |
| 72 (upper zone) | 21.2 | **8.5** | 21.1 | **8.9** |

B3 options: `--b3-processor on --b3-scanner on`. EMPIRICAL (one deterministic run each). The LLE runs the ARM program load, so it applies the same routine: this checks the mapping into the native engine, not the instrument.

```bash
NS4_WAVE_TABLES=<OS update container> cargo run --release -p nord-tools --bin lle_census_native -- "$BACKUP" "$WORK" \
  --event 1500:on:60:100 --event 9500:off:60 --ticks 14000 --organ-only --only-file only.txt [--organ-octave-limit]
```

## 3. Factory programs affected

`cargo run --release -p nord-tools --bin organ_octave_census -- "$BACKUP"`: **1 of 384**, `B3 Dual Samba`, layer B, +2 played as +1.

## 4. The switch

`--organ-octave-limit` (`Stage4Engine::organ_octave_limit`, default off, D22). The limit is recomputed from the current split state for every render chunk and before an organ note starts, so panel split edits reach held notes; the stored shift is kept (export unchanged). Layer Init keeps the switch. No allocation.

## Implications

- The 18 to 20 dB of `B3 Dual Samba` in [organ-dry-gap-by-model](organ-dry-gap-by-model.md) was this rule.
- Default and `render_hash` unchanged.

## Follow-ups

- The piano (and synth) native layers do not apply the rule. Trace which class their stores pass and port it.
- A split change while a key is held: the native layer moves the held note too; the firmware behaviour was not run.
- Remaining gap on this program (8 to 9 dB): Leslie, not attributed here.

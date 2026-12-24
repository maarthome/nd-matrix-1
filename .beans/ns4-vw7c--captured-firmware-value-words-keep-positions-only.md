---
# ns4-vw7c
title: 'Captured firmware value words: CSVs keep positions only'
status: in-progress
type: task
priority: normal
created_at: 2026-12-24T13:00:00Z
updated_at: 2026-12-24T13:00:00Z
parent: ns4-u8o2
---

## Context
[#1328](https://github.com/ymatrix1/nd-matrix-1/pull/1328) removed the percussion weights from the code and three CSVs. Eight more files of `docs/research/data/` still held words captured from the firmware.

## Higher Goal
No firmware table in the repository (D20, D128). What the code needs is read from the user's own OS update file (`NS4_WAVE_TABLES`), as `organ/b3_perc_weights.rs` does.

## Classification

| File | Words held | Class | Source of the values | Consumer | Action |
|---|---|---|---|---|---|
| `bass-real-keys.csv` | window and generator weights (float hex) | C | partial taper table of `bank0_CODE` times the level law; generator tables | compiled (opt-in Bass stage), ARM tools | positions only (PR 1) |
| `bass-real-levels.csv` | 144 drawbar level parts (integers the ARM computes) | C | closed form: drawbar curve times the routine's literals | compiled (opt-in Bass stage), ARM tools | removed (PR 1) |
| `bass-state.csv` | window increments and gain step per key | C | key taper and percussion tables | tests only | PR 2 |
| `bass-fw-keys.csv` | the same per footage | C | key taper and percussion tables | tests only | PR 2 |
| `organ-percussion-oracle-words.csv` | key-down words of note 60 | C (table words), D (voice records) | tables of `bank0_CODE`; ARM runtime output | tests only | table words positions only (PR 3); voice records unchanged, owner review |
| `keydown-organ-keys.csv` | ARM key-down messages | C | tables of `bank0_CODE` | tool input and citations | PR 4 |
| `keydown-organ-models.csv` | the same, models 2, 4, 5 | C | tables of `bank0_CODE` | tool input and citations | PR 4 |
| `b3-fw-install-delta.csv` | 40 scalar DM words of the model 0 install state | D (as `bass-fw-install-delta.csv`, D128) | ARM install output, not a table of the file | compiled (opt-in B3 stage), tests | unchanged, owner review |

None of the eight feeds a default sound: each is test input, tool input, or part of an opt-in stage that is not built without the update file.

## Acceptance Criteria
- [x] Each file classified
- [ ] Class B / C files keep positions only; values come from the update file at run time (PR 1 to 3 done, PR 4 open)
- [ ] Rust and Python tests stop the values from coming back
- [ ] `render_hash` equal to `main`, with and without `NS4_WAVE_TABLES`
- [ ] One draft PR per family, none merged by the agent

## Out of Scope
Rewriting Git history (the old values stay there; owner's decision). Changing defaults.

## Summary of Changes
PR 1: `bass-real-keys.csv` holds `key,entry,wheel,window,index`; `bass-real-levels.csv` is gone; `organ/b3_bass_tables.rs` reads the partial taper from the file; `organ/b3_bass_partials.rs` computes the levels.

PR 2: `bass-state.csv` holds `key,window,index` and `bass-fw-keys.csv` `key,footage,window,index`; `organ/b3_fw_key_tables.rs` computes the Bass words from the file. Both regenerate byte for byte from the ARM run. The word and golden tests now need the update file.

PR 3: the window, generator weight, `G` and carrier words of `organ-percussion-oracle-words.csv` have no value and are computed from the file, bit exact. The voice record words stay as captured.

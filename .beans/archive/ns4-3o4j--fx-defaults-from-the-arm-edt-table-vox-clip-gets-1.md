---
# ns4-3o4j
title: 'FX defaults from the ARM Edt table: Vox clip gets +1.13 worse'
status: completed
type: task
priority: low
created_at: 2026-12-18T22:05:15Z
updated_at: 2026-12-26T19:00:00Z
parent: ns4-4qrk
---

**Context**: firmware-parity-audit row 4: --fx-defaults-firmware moves 341 programs, 55 over the criterion, words VERIFIED (D101), no init-patch clip (OQ34); Vox score +1.13.

**Higher Goal**: decide the FX defaults flip with evidence. Note: the sweep loads each program first, so the flag resets its saved FX settings to all eight table values; the 55 programs and the Vox regression measure that preset reset. Seven of the eight constructor defaults are already adopted; the remaining difference is the reverb_mix default.

**Acceptance Criteria**
- [x] Measure the preset-reset effect and the remaining reverb_mix default difference separately
- [x] Init-patch hardware clip or a LLE comparison for the 8 chain defaults (LLE: 8 of 8 ARM cells, DSP words for 4; D1711)
- [x] Why Vox A:84 worsens: closed as not reachable (D1711). The score came from a preset reset the flag no longer does; which word moved it is not established
- [x] Owner decision recorded

**Out of Scope**: reverb ports.

## Summary of Changes

- `--fx-defaults-firmware` skips chains that loaded a program; `--fx-defaults-reset-firmware` and `--fx-defaults-reset7-firmware` keep the old overwrite as ablations (D347).
- Sweep of 384 programs: flag now moves 0; reset 380 changed / 56 over the criterion; reset7 307 / 53, so the reverb word adds 3. Census of saved words: `fx-defaults-census.csv`. Note: [fx-defaults-reset-split](../docs/research/fx-defaults-reset-split.md).
- Still open: init-patch hardware clip (OQ34) and the owner decision on `reverb_mix` 0.299 as the bare-layer default (stays opt-in, no flip proposed).

2026-12-23: D410 (#1027) made `reverb_mix` 38/127 the bare-layer default, so all eight constructor defaults are adopted and the open `reverb_mix` decision in the Summary is settled. Remaining: the init-patch clip or LLE comparison (OQ34) and the Vox A:84 cause.

2026-12-26 sweep: left: init-patch hardware clip or LLE comparison of the 8 chain defaults (OQ34, still open) and the Vox A:84 cause (hardware-clip score not re-run). Status set to in-progress.

2026-12-26: LLE comparison done with `tools/arm_fx_defaults.py` ([fx-defaults-lle](../docs/research/fx-defaults-lle.md)). No default changed. The hardware init-patch and Cathedral tail clips stay under OQ34.

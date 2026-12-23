---
# ns4-cmpv
title: 'FX: validate compressor position, rate and Fast against the ARM and the SHARC oracle'
status: completed
type: task
priority: high
created_at: 2026-12-23T06:00:00Z
updated_at: 2026-12-23T06:00:00Z
---

## Context
Feature census: "compressor position and rate assumed" (117 programs, opt-ins `compressor_first`, `eq_comp_rate`) and "Compressor Fast ignored" (14 programs, opt-in `compressor_response`, D362).

## Higher Goal
The native FX chain does what the firmware does, with the LLE as oracle.

## Acceptance Criteria
- [x] Compressor position read from the stage chain the ARM installs
- [x] Fast polarity and words read from the ARM program recall
- [x] Port with Fast nulls against the SHARC oracle
- [x] Verdict per switch: ready for default or not

## Out of Scope
Default flips. `eq_comp_rate` (PR 1284). The second compressor detector (PR 1266).

## Summary of Changes
`tools/fx_stage_order.py`, D1288, `fx_live_native comp --comp-fast`, `fx_compressor_row.py chain --fast`, [fx-compressor-validate](../docs/research/fx-compressor-validate.md).

---
# ns4-psc1
title: 'Piano voice start counter against the LLE'
status: completed
type: task
priority: normal
created_at: 2026-12-23T11:30:00Z
updated_at: 2026-12-23T12:30:00Z
parent: ns4-lle1
---

## Context
`--piano-stream-edges` (D1247) left one thing open: the counter a sample voice starts with.

## Higher Goal
Make the native core match the firmware on every factory program, with the LLE as oracle (epic `ns4-lle1`).

## Acceptance Criteria
- [x] The start counter is observed in the emulated ARM and SMP (`tools/arm_smp_start.py`).
- [x] The port is corrected behind the same opt-in switch; default renders unchanged.
- [x] Research note, spec, decision, ROADMAP and tests.

## Out of Scope
Making the switch the default (D22), the stop at `F-9`, level, synth, FX, cabinets.

## Summary of Changes
The first call reads position -4 (the SMP clears the counter, the ARM writes none). `piano/stream_edge.rs` starts note and key-up voices there under `--piano-stream-edges`.

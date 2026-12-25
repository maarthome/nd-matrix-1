---
# ns4-dfde
title: 'FX: port the organ delay time cross-fade (opt-in)'
status: completed
type: task
priority: normal
created_at: 2026-12-23T16:00:00Z
updated_at: 2026-12-23T16:00:00Z
---

## Context
ROADMAP "FX wiring leftovers": the delay routine and the feedback path with effects. Most parts were already ported.

## Higher Goal
The native delay does what the firmware does.

## Acceptance Criteria
- [x] Check what main and the open PRs already hold
- [x] Capture the missing behaviour on the ARM and the SHARC oracle
- [x] Port it opt-in with a bit identical default and tests
- [x] Count the factory programs affected

## Out of Scope
Default flips. The piano and synth units' time change (ARM path, not decoded).

## Summary of Changes
`fx/fw_delay_fade.rs` (`--fx-delay-time-fade`), `tools/fx_delay_fade.py`, [fx-delay-fade](../../docs/research/fx-delay-fade.md), ROADMAP and spec.

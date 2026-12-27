---
# ns4-fg04
title: 'Synth: the default amp envelope puts no velocity on the attack'
status: todo
type: bug
priority: high
created_at: 2026-12-27T04:00:00Z
updated_at: 2026-12-27T04:00:00Z
---

## Context
[Census](../docs/research/feature-gap-census.md): 289 programs sound a synth layer. `synth_fw_adr_law` ports it and is off (D1380).

## Higher Goal
Synth attacks follow velocity as the firmware does.

## Acceptance Criteria
- [ ] Default render matches the firmware attack at three velocities
- [ ] `synth_fw_adr_law` default on, or the reason recorded

## Out of Scope
Filter envelope depth (ns4-o000).

## Summary of Changes
None yet.

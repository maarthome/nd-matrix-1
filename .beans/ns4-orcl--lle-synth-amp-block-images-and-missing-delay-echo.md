---
# ns4-orcl
title: 'LLE: synth Amp Sim adds block-rate images, a full-wet delay returns no echo'
status: todo
type: task
priority: high
created_at: 2026-12-24T20:00:00Z
updated_at: 2026-12-24T20:00:00Z
parent: ns4-lle1
---

## Context
Two oracle faults found while explaining the worst census rows ([census-worst-programs-1224](../docs/research/census-worst-programs-1224.md) s3, s4): an Amp Sim on a synth layer adds lines at multiples of `F / 16` around the note, and a delay at mix 127 mutes the dry path and returns no echo. EMPIRICAL.

## Higher Goal
The oracle is right about the FX, so the native core can be measured against it.

## Acceptance Criteria
- [ ] The step that adds the images is found and fixed behind an opt-in
- [ ] A 20 ms full-wet delay returns its echo in both oracle configurations
- [ ] The rows flagged `synth_amp_model` and `delay_full_wet` are measured again

## Out of Scope
Native effects and their defaults.

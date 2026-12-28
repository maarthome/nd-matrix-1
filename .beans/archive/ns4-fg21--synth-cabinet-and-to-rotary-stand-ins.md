---
# ns4-fg21
title: 'Amp cabinet on synth layers and To Rotary on piano / synth are stand-ins'
status: completed
type: task
priority: low
created_at: 2026-12-27T04:00:00Z
updated_at: 2026-12-27T04:00:00Z
---

## Context
[Census](../docs/research/feature-gap-census.md): cabinet 7 programs, To Rotary 2.

## Higher Goal
These amp types sound as on the hardware.

## Acceptance Criteria
- [x] `synth_cab`, `leslie_bus`, `to_rotary_no_drive` compared and decided

## Out of Scope
Organ rotary.

## Summary of Changes
Decided on 2026-12-28 (pull request 1985, D1985):

| Switch | Decision | Reason |
|---|---|---|
| `synth_cab` | default on (`--legacy-synth-cab`) | words and level match the firmware; 6 better / 1 worse against the LLE; guard programs unchanged |
| `leslie_bus` | stays opt-in | the piano / synth feed into the Leslie has no firmware or LLE reference (D22 condition 2), and it moves `Rotor EP` by -7.2 dB and `Rotor Clav` by -7.8 dB |
| `to_rotary_no_drive` | stays opt-in | no firmware word says whether type 7 drives; both factory programs render byte identical with and without it |

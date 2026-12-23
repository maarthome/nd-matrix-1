---
# ns4-ooct
title: Organ Octave Shift limit by key zone (opt-in)
status: completed
type: task
priority: normal
created_at: 2026-12-23T11:05:00Z
updated_at: 2026-12-23T12:00:00Z
---

## Context
The organ dry colour against the LLE was off; after #1317 and #1327 one residue was a port error: the native engine applied the stored Octave Shift to every key (OQ95).

## Higher Goal
Native core equal to the firmware, with the LLE as oracle.

## Acceptance Criteria
- [x] Rule derived from the ARM and checked exhaustively
- [x] Opt-in; default bit identical
- [x] Checked against the LLE; affected programs counted

## Out of Scope
- Piano and synth layers; changing a default

## Summary of Changes
`--organ-octave-limit`, `engine/zone_octave.rs`, `tools/arm_octave_limit.py`, `organ_octave_census`, research note; OQ95 answered. 1 of 384 factory programs.

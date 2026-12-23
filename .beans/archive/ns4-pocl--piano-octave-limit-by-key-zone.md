---
# ns4-pocl
title: Piano Octave Shift limit by key zone (opt-in)
status: completed
type: task
priority: normal
created_at: 2026-12-23T14:05:00Z
updated_at: 2026-12-23T14:40:00Z
---

## Context
Follow-up of the organ limit: the native piano applied the stored Octave Shift on every key.

## Higher Goal
Native core equal to the firmware, with the LLE as oracle.

## Acceptance Criteria
- [x] Firmware behaviour checked on the ARM and the LLE
- [x] Opt-in; default bit identical
- [x] Affected factory programs counted

## Out of Scope
- The synth per-zone form; changing a default

## Summary of Changes
`--piano-octave-limit`, piano layers in `engine/zone_octave.rs` and `organ_octave_census`, research note s5. 0 of 384 factory programs.

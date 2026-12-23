---
# ns4-vcur
title: 'Aux KB and Extern velocity curves from the ARM'
status: completed
type: task
priority: normal
created_at: 2026-12-23T04:30:00Z
updated_at: 2026-12-23T06:30:00Z
parent: ns4-lle1
---

## Context
Row 4 of [audio-remaining](../../docs/research/audio-remaining.md): the Touch curves were ported, the menu velocity curves were open.

## Higher Goal
Make the native core match the firmware, with the LLE as oracle (epic `ns4-lle1`).

## Acceptance Criteria
- [x] Settings, application points and laws read from the ARM ([system-velocity-curves](../../docs/research/system-velocity-curves.md)).
- [x] `--firmware-velocity-curves`, default off, tables loaded from the user's OS file, with tests and spec.

## Out of Scope
An internal-velocity input on piano and synth. Plugin parameter. Hardware check.

## Summary of Changes
D1307, `engine/fw_velocity_curves.rs`.

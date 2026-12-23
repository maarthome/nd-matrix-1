---
# ns4-voxk
title: 'Vox attack: the ARM key-down work time'
status: completed
type: task
priority: normal
created_at: 2026-12-23T04:00:00Z
updated_at: 2026-12-23T05:00:00Z
parent: ns4-lle1
---

## Context
[arm-tick-timers](../../docs/research/arm-tick-timers.md) left 3 / 17 / 47 ticks as possible lower bounds.

## Higher Goal
Make the native core match the firmware, with the LLE as oracle (epic `ns4-lle1`).

## Acceptance Criteria
- [x] ARM work counted and the tick counts explained ([arm-vox-key-timing](../../docs/research/arm-vox-key-timing.md)).

## Out of Scope
Behaviour changes. Hardware timing.

## Summary of Changes
D1278, `tools/arm_vox_timing.py`, corrected notes. No engine change.

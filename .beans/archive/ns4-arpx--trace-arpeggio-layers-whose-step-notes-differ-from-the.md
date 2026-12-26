---
# ns4-arpx
title: Trace arpeggio layers whose step notes differ from the ARM
status: completed
type: task
priority: normal
created_at: 2026-12-26T10:00:00Z
updated_at: 2026-12-26T18:00:00Z
---

## Context
Seven factory layers differ in step pitches from the ARM at every index shift ([causes](../../docs/research/arm-native-event-diff-causes.md)). The harness clock phase may explain some.

## Higher Goal
Native arpeggios play the firmware's notes.

## Acceptance Criteria
- [x] Each of the seven layers is assigned a cause (engine, harness phase, or first-key arrival)
- [x] Engine causes get a test and an opt-in or a fix (no engine cause found)

## Out of Scope
Default flip of the step law (D1297).

## Summary of Changes
Causes in [arm-native-event-diff-causes](../../docs/research/arm-native-event-diff-causes.md): Poly Random direction (2 layers), the ARM step at the first key (4), a native edge the trace cannot see (1); the step law default resolved the rest. The diff tool handles all three; `arp_notes` is 0.

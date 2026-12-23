---
# ns4-sst2
title: 'Second sostenuto press is ignored under the pedal hold switch'
status: completed
type: bug
priority: normal
created_at: 2026-12-23T13:10:00Z
updated_at: 2026-12-23T13:30:00Z
parent: ns4-lle1
---

## Context
A review of the pedal hold switch (D1277) found that two pedals assigned Sostenuto share one hold. The notes on D1331 left three small corrections.

## Higher Goal
Make the native core match the firmware, with the LLE as oracle (epic `ns4-lle1`).

## Acceptance Criteria
- [x] What the firmware does with a second press and with one release is observed in the emulated ARM.
- [x] `--firmware-sustain-hold` ignores a second press, with a test; default renders unchanged.
- [x] D1331 notes: the Implications wording, the ring clear citation, and the probe reads its preload back.

## Out of Scope
The piano layers' sostenuto rule, a pedal board harness, default changes (D22).

## Summary of Changes
The firmware keeps one sostenuto flag: a second press captures nothing and one release ends the hold. The engine now does the same for organ and synth layers under the switch.

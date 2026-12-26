---
# ns4-smlo
title: "Mono Low / High priority: the ARM returns to a held key only within 80 ms"
status: completed
type: task
priority: normal
created_at: 2026-12-26T10:00:00Z
updated_at: 2026-12-26T19:00:00Z
---

## Context
`E/Americana II` layer B (Sample, mono, low priority) releases on the ARM where native returns. Traced: not a sample rule. Under Low and High priority the ARM returns only to a key pressed less than 80 ms before the release, on analog layers too ([synth-voice-mode](../docs/research/synth-voice-mode.md) s2.1).

## Higher Goal
Mono note priority matches the firmware.

## Acceptance Criteria
- [x] ARM behaviour established (listing and run, analog and unbound sample layers; a bound sample still sends no words in the harness)
- [x] Native matches it behind a switch or a recorded decision, or the difference is recorded as intended

## Out of Scope
Priority Off, which has no window.

## Summary of Changes
Research and the `arm_voice_mode.py hold` check only. The port is in `synth/voice_alloc.rs`, which another session owned at the time.

2026-12-26: ported, on by default ([D1706](../../docs/decisions/D1706-mono-hold-window.md), `--legacy-synth-mono-hold-window`), tests in `synth/press_order.rs`.

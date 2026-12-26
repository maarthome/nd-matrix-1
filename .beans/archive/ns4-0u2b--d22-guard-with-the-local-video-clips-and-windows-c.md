---
# ns4-0u2b
title: D22 guard with the local video clips and Windows CPU timing
status: completed
type: task
created_at: 2026-12-26T17:40:01Z
updated_at: 2026-12-26T17:40:01Z
parent: ns4-xc5n
---

## Context
[remaining-work](../docs/research/remaining-work-2026-12-26.md) section 3.3 lists checks that need the owner's PC: the D22 clip guard with the local video clips and Windows CPU timing.

## Higher Goal
Default flips are decided on measured numbers (D22).

## Acceptance Criteria
- [x] 17-clip mean and 384-program sweep on current `main` and with each waiting flip
- [x] Each worse result explained against the LLE or the firmware, or marked not explained
- [x] Release CPU timing on Windows: block cost with and without FX workers, organ Bass, 2x frame
- [x] `clap-validator` on the built CLAP

## Out of Scope
Default changes, constant tuning, DAW checks, VST3 validation (no validator installed on the machine).

## Summary of Changes
`docs/research/d22-guard-video-clips.md` and its data file.

---
# ns4-atf1
title: 'Answer what level, reverb tail and filters can come from the firmware'
status: completed
type: task
created_at: 2026-12-26T15:00:00Z
updated_at: 2026-12-26T18:00:00Z
---

## Context
The owner asked whether absolute level, filters and reverb tail can be taken from the firmware instead of a real keyboard (OQ24, OQ86, OQ21b).

## Higher Goal
Close what the LLE can settle and name what still needs a recording.

## Acceptance Criteria
- [x] Organ level against the LLE, default and `--legacy-organ-level`
- [x] Grand Pad tail against the LLE with the FX cores at the firmware rate
- [x] Filter gap listed, with porting work marked
- [x] Research note and data

## Out of Scope
- Porting the reverb call rate
- Any default change
- Hardware recordings

## Summary of Changes
`docs/research/absolute-level-tail-filter-vs-lle.md` and three data files. No code change.

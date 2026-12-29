---
# ns4-sf02
title: 'Check whether .nsmp4 \0stk +0x3E float or +0x09..+0x11 fields affect DSP playback'
status: todo
type: task
priority: low
created_at: 2026-12-29T17:05:00Z
updated_at: 2026-12-29T17:05:00Z
---

## Context
Follow-up to `ns4-fg24` (PR #2018). The OS v1.66 ARM `\0stk` v11 loader (`0xC01D9284..0xC01D9494`) reads header fields into stroke struct `+0x18..+0x50`, but the trailing `f32 BE` at `+0x3E` (20.0 in 5442 of 7418 factory strokes, 0.0 in 32, 0.8..5.5 in bass/plucked) sits past `+0x39` gain and is not read by that loop.

## Higher Goal
Every non-constant field in `\0stk` is either traced to a DSP consumer or confirmed unused by playback.

## Acceptance Criteria
- [ ] Confirm via ARM trace or LLE whether `\0stk` `+0x3E` is read anywhere in sample playback
- [ ] Document the exact roles of the fields inside `+0x09..+0x11` stored at stroke struct `+0x24..+0x2C`
- [ ] Update `docs/specs/cbin-and-presets.md` section 5.3 with the findings

## Out of Scope
`meta` chunk and `\0sty` 4.2 extension (covered in PR #2018).

## Summary of Changes
None yet.

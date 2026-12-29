---
# ns4-sf02
title: 'Check whether .nsmp4 \0stk +0x3E float or +0x09..+0x11 fields affect DSP playback'
status: completed
type: task
priority: low
created_at: 2026-12-29T17:05:00Z
updated_at: 2026-12-29T18:28:00Z
---

## Context
Follow-up to `ns4-fg24` (PR #2018). The OS v1.66 ARM `\0stk` v11 loader (`0xC01D9284..0xC01D9494`) reads header fields into stroke struct `+0x18..+0x50`, but the trailing `f32 BE` at `+0x3E` (20.0 in 5442 of 7418 factory strokes, 0.0 in 32, 0.8..5.5 in bass/plucked) sits past `+0x39` gain and is not read by that loop.

## Higher Goal
Every non-constant field in `\0stk` is either traced to a DSP consumer or confirmed unused by playback.

## Acceptance Criteria
- [x] Confirm via ARM trace that `\0stk` `+0x3E` is past the v11 parser cursor (`0xC01D943C` skips `0x38..EOF`)
- [x] Document the exact byte offsets inside `+0x09..+0x11` and v11 tail stored at stroke struct `+0x24..+0x50`
- [x] Exact offsets recorded here (also ready to copy into `docs/specs/cbin-and-presets.md` section 5.3 after PR #2018 merges)

## Out of Scope
`meta` chunk and `\0sty` 4.2 extension (covered in PR #2018).

## Summary of Changes
Exact byte-by-byte OS v1.66 ARM `\0stk` v11 parser map (`0xC01D9284..0xC01D9494`):
- `+0x05` (`u8`): `root_key` -> `[r6, #0x18]`
- `+0x06..+0x07` (`u16 BE`): `sample_rate` -> `[r6, #0x1C]`
- `+0x08` (`u8`): `channels` -> `[r6, #0x20]`
- `+0x09..+0x0B` (`u24 BE`): -> `[r6, #0x24]`
- `+0x0C` (`u8`): -> `[r6, #0x28]`
- `+0x0D..+0x0F` (`u24 BE`): -> `[r6, #0x2C]`
- `+0x10..+0x11` (`u16 BE`): discarded (`0xC01D9364`)
- `+0x12..+0x15` (`u32 BE`, `w1`): -> `[r6, #0x30]`
- `+0x1B..+0x1E` (`u32 BE`, `w2`): -> `[r6, #0x38]`
- `+0x24..+0x27` (`u32 BE`, `w3`): -> `[r6, #0x40]`
- `+0x28..+0x2A` (`u24 BE`): -> `[r6, #0x44]`
- `+0x2D..+0x30` (`u32 BE`, `w4`): -> `[r6, #0x48]`
- `+0x33..+0x36` (`u32 BE`, v11 only): -> `[r6, #0x4C]`
- `+0x37` (`u8`, v11 only): -> `[r6, #0x50]`
- `0x38..EOF` (including `+0x39` and `+0x3E` floats): skipped by `0xC01D943C` in the ARM header parser.

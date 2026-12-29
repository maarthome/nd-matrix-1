---
# ns4-fg24
title: '`.nsmp4` stroke record, `meta` chunk and extension fields are not decoded'
status: completed
type: task
priority: low
created_at: 2026-12-27T04:00:00Z
updated_at: 2026-12-29T16:33:00Z
---

## Context
[Note](../docs/research/file-feature-gaps.md): `stk` +0x09..0x11, +0x2D, +0x3E (51 sounds off default), the `meta` chunk and the 4.2 `sty` extension.

## Higher Goal
Every stored field has a known meaning.

## Acceptance Criteria
- [x] Each field traced to a firmware reader, or recorded as unused

## Out of Scope
Sty EQ and velocity fields.

## Summary of Changes
- Recorded OS v1.66 ARM findings in `docs/specs/cbin-and-presets.md` section 5.3:
  - `meta` chunk (`atem`, version 1, 12 bytes): 0 hits in `>= 0xC00A0000` (not read by sample audio loader); appears only in chunk tables at `0xC0016560`, `0xC0032934`, `0xC00430F4`, `0xC0047CB8`.
  - `\0stk` v11 header (`0xC01D9284..0xC01D9494`): sequentially read into stroke struct `+0x18..+0x50`; trailing `f32 BE` at `+0x3E` (20.0 in 5442 of 7418 factory strokes, 0.0 in 32, 0.8..5.5 in bass/plucked) sits past the `+0x39` gain float and is not read by that loop (`EMPIRICAL`).
  - `\0sty` 4.2 extension (`+92..+107`, 16 bytes): parser `0xC01D23F8..0xC01D2998` stops at `+90` (`+91` unused). Across all 23 108-byte factory files, only two values appear (16 files zero except `+94 == 1`, 7 String Quintet files handled by `sample_string_release.rs`).

## Triage 2026-12-29

Completed: `meta` recorded as unused by the audio loader; `\0stk` v11 reader and `\0sty` 4.2 extension documented with OS v1.66 ARM addresses and factory census counts.

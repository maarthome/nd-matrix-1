---
# ns4-fg23
title: '`.nsmp4` author is always empty: the parser reads two bytes early'
status: completed
type: bug
priority: low
created_at: 2026-12-27T04:00:00Z
updated_at: 2026-12-29T16:30:00Z
---

## Context
[Note](../docs/research/file-feature-gaps.md): `cbin/sample.rs` reads offset 74 of the `hdr` chunk, the text starts at 76. 191 of 195 factory files have one.

## Higher Goal
The library shows the sound's author.

## Acceptance Criteria
- [x] Test with a synthetic chunk, offset fixed
- [x] Category chunk decoded or recorded as unused

## Out of Scope
Library UI.

## Summary of Changes
- Author offset fix (`76..108`) was already merged on `main`.
- Added `Nsmp4Category` parser in `crates/nord-core/src/cbin/sample.rs` (attached as `Nsmp4Instrument::category`) for the 8-byte `\0cat` chunk (`category: payload[0]`, `subcategory: payload[1]`).
- Recorded `\0cat` as unused by the OS v1.66 ARM sample audio loader (`tac\0` has 0 hits in `>= 0xC00A0000`, appearing only in chunk tables at `0xC00164C8`, `0xC003289C`, `0xC00430FC`, `0xC0047BA0`) and as an `EMPIRICAL` 1:1 bijection with the 15 factory sample folders across all 195 `.nsmp4` files.
- Added synthetic unit test `test_parse_cat_chunk_reads_category_and_subcategory`.
- Updated `crates/nord-tools/src/synth_usage/sample_facts.rs` and `docs/specs/cbin-and-presets.md` section 5.3.

## Triage 2026-12-29

Completed: author offset fixed on `main`; `\0cat` chunk decoded into `Nsmp4Instrument::category` and documented as unused by the OS v1.66 ARM audio loader.

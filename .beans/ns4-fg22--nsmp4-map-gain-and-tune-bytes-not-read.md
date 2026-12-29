---
# ns4-fg22
title: 'Sample map: per-key value and section gains of `.nsmp4` are not read'
status: in-progress
type: task
priority: high
created_at: 2026-12-27T04:00:00Z
updated_at: 2026-12-29T16:25:00Z
---

## Context
[Note](../docs/research/file-feature-gaps.md): a 24-bit per-key value that looks like a gain (83 sounds, 49 programs; ASSUMED), a signed triple (4 sounds) and other map values (up to 67 sounds) are ignored.

## Higher Goal
Sample sounds have the level balance the file stores.

## Acceptance Criteria
- [x] Loader offsets traced on the ARM (OS v1.66 `bank0_CODE.bin`): per-key `0..2` -> `sample_obj + 0x7D0 + 4*k`; per-key `3..5` skipped (unused); section `0x506..0x523` -> `sample_obj + 0x27C..+0x2E0`
- [ ] Playback consumer of `sample_obj + 0x7D0` and `sample_obj + 0x2C8..0x2E0` traced and applied (or confirmed unused)

## Out of Scope
Sty velocity fields, peaking EQ (ns4-sq7e).

## Summary of Changes
- Added read-only `SampleMapGains` parser in `crates/nord-core/src/cbin/sample.rs` (attached as `Nsmp4Instrument::map_gains`) with synthetic unit test `test_parse_map_gains_reads_key_values_and_section_fields`.
- Updated `crates/nord-tools/src/synth_usage/sample_facts.rs` struct literal.
- Updated `docs/specs/cbin-and-presets.md` section 5.3 with OS v1.66 ARM loader offsets (`0xC01D7EA0..0xC01D7F78`, `0xC01D7F08..0xC01D7F30`, `0xC01D859C..0xC01D8A00`).
- Default audio is unchanged (no direct read of `+0x7D0` was found in `0xC01C0000..0xC01F0000`).

## Triage 2026-12-29

State at main `d8a26f510`: parser offsets traced on ARM and read into `SampleMapGains`. Per-key bytes `3..5` are proven unused by OS v1.66 ARM. Playback consumer of `+0x7D0` and remaining section gains remains open.

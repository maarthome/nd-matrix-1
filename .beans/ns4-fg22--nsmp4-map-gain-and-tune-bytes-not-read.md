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
- [x] Section fields `0x506..0x523` traced to the Unison voice builder (`0xC01E54BC..0xC01E595C`) and `+0x7D0` confirmed unread in `0xC01C0000..0xC01F5000` (only init `0xC01D7078`, load `0xC01D7DD8`, `memset` clear `0xC01DB034`)

## Out of Scope
Sty velocity fields, peaking EQ (ns4-sq7e); changing default Unison voice gains/detunes without a dedicated opt-in LLE comparison.

## Summary of Changes
- Added read-only `SampleMapGains` parser in `crates/nord-core/src/cbin/sample.rs` (attached as `Nsmp4Instrument::map_gains`) with synthetic unit test `test_parse_map_gains_reads_key_values_and_section_fields`.
- Updated `crates/nord-tools/src/synth_usage/sample_facts.rs` struct literal.
- Updated `docs/specs/cbin-and-presets.md` section 5.3 with OS v1.66 ARM loader offsets (`0xC01D7EA0..0xC01D7F78`, `0xC01D7F08..0xC01D7F30`, `0xC01D859C..0xC01D8A00`) and Unison voice builder readers (`0xC01E54BC..0xC01E595C`).
- Confirmed `+0x7D0` has only 3 direct refs in `0xC01C0000..0xC01F5000` (init, load, `memset` clear) and 0 literal pool hits; default audio is unchanged.

## Triage 2026-12-29

State at main `d8a26f510`: loader and Unison voice builder consumers traced on ARM; `+0x7D0` unread in `0xC01C0000..0xC01F5000`; per-key bytes `3..5` skipped. Factory census of all 195 `.nsmp4` files confirms `0x517/0x51A/0x520` are constant `0x804DD` (`-6 dB`) while `0x50A` (`15` in 186, `20/0/30` in 9) and `0x50C` (`40` in 182, `30/50/0/60` in 13) match `synth/sample_unison.rs` `DETUNE_2_CENTS = 0.573` and `DETUNE_3_CENTS = 1.525`. Per-sample Unison detune wiring (opt-in) is a clean follow-up.

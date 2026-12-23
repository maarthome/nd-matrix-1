---
# ns4-m2uw
title: Say whether synth layers need their own Mod 2 words
status: completed
type: task
created_at: 2026-12-23T07:00:00Z
updated_at: 2026-12-23T07:00:00Z
---

## Context
The Mod 2 stage plays the piano unit's words on every layer (ASSUMED, OQ21a). The synth unit's words differ for CHOR variation, VIBE, SPIN variation and ENS.

## Higher Goal
The native core matches the firmware.

## Acceptance Criteria
- [x] Every synth word the ARM writes is classified against the piano word
- [x] The classification is pinned by tests on the committed captures
- [x] No Rust behaviour change

## Out of Scope
Retuning the filter words to the host rate, the static image rows, hardware clips.

## Summary of Changes
`tools/fx_mod2_unit_words.py`: every difference is a doubled delay or the same filter corner at twice the rate. OQ21a, census, spec and `fw_mod2.rs` comment updated.

Correction (2026-12-23): the ARM writes need no per unit words, but the static `VIBE` tap and `ENS` centre delay words are not doubled on the synth unit (found by PR 1305), so those two do differ.

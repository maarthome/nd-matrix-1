---
# ns4-vto1
title: 'VERIFIED tags in organ/: every tag names a runnable check'
status: completed
type: task
priority: normal
created_at: 2026-12-27T00:30:00Z
updated_at: 2026-12-27T00:30:00Z
---

## Context
`tools/check_verified.py` (PR 1729) listed 176 VERIFIED tags under `crates/nord-core/src/organ` that name no existing check.

## Higher Goal
Every VERIFIED tag is true and testable.

## Acceptance Criteria
- [x] Each entry names a check that was run, gets a new test, or is retagged
- [x] Image-gated tests ran with the OS update files present
- [x] Only organ lines leave the baseline

## Out of Scope
The three constants PR 1764 changes (`PERC_ON_DRY_GAIN`, `SMOOTH_KEEP`, `OUTPUT_LEVEL`).

## Summary of Changes
173 of 176 entries removed from `tools/verified-baseline.txt`. New tests in `organ/image_word_tests.rs`, `farfisa_fw`, `percussion_fw_env`. Record: [organ-verified-tags](../docs/research/organ-verified-tags.md).

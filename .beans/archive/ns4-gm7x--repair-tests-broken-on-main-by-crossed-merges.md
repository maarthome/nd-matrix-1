---
# ns4-gm7x
title: Repair tests broken on main by crossed merges
status: completed
type: bug
priority: high
created_at: 2026-12-27T04:00:00Z
updated_at: 2026-12-27T04:40:00Z
---

## Context
A run of the full gates and of the `nord-core` library tests with the OS v1.66 image on merged `main` found tests that PRs merged close together had broken. Each PR was correct on its own base.

## Higher Goal
`main` passes its tests, with and without the local firmware images.

## Acceptance Criteria
- [x] The three `nord-core` failures without firmware pass
- [x] The three `synth::tests_boxxx_default` failures with the firmware image pass
- [x] The OLED strings test no longer reads a deleted file

## Out of Scope
Engine behaviour and defaults.

## Summary of Changes
- Run switches test: `synth_ladder_oversample` (D1731) is in the opt-in set.
- Glide pass test: reads `PASSES_PER_SEC` instead of parsing source text.
- Amp gain ladder test: Filter Drive off, so velocity does not scale its curve.
- Boxxx default tests: the comparison layer starts from the current engine defaults, so later defaults (`fw_env_law_ladder`, and with an OS update file stage Unison, wave bank, ladder makeup) no longer fail them.
- OLED strings test: dropped the check of the deleted panel hint table.

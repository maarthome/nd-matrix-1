---
# ns4-q7fe
title: Native synth filter far under the LLE on some programs
status: completed
type: bug
priority: normal
created_at: 2026-12-26T09:00:00Z
updated_at: 2026-12-26T12:00:00Z
parent: ns4-lle1
---

## Context
[w15-synth-probes](../docs/research/w15-synth-probes.md) s5: Danceflr Peak MW and Dramatic Opening are 20 and 47 dB under the census median, and come back to -3 and -4 dB with the filter off on both sides. No existing option explains them.

## Higher Goal
Make the fast synth engine sound like the firmware.

## Acceptance Criteria
- [x] Cutoff and filter envelope words of both programs traced against the native filter
- [x] Filter ablation run over every synth program with `level_rel` under -10 dB
- [x] Opt-in fix with a test, or a research note that says why not

## Out of Scope
Default flips without the owner's OK.

## Summary of Changes
2026-12-26 (W18): explained in [synth-quiet-filter-w18](../docs/research/synth-quiet-filter-w18.md). Danceflr Peak MW is the raw type 3 stage (`--synth-stage3`); Dramatic Opening is the LFO range and start phase (`--synth-lfo-unipolar`, `--synth-fw-lfo-gen`). Traced by patching one stored field at a time against the LLE, not by reading the DSP words. Ablation run on the 12 synth programs under -10 dB. No new engine code, so no new engine test; pull request 1595 makes the first two switches the default. ScissorSplit Whl and Short Chords need the cutoff factor, which is the owner's call (D1712).

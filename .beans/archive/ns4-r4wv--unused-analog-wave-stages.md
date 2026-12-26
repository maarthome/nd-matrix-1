---
# ns4-r4wv
title: Port the SUB OSC 1 and 2, SYNC 0 and SHAPE SINE 6 stages
status: completed
type: task
created_at: 2026-12-23T20:30:00Z
updated_at: 2026-12-23T21:00:00Z
parent: ns4-lle1
---

## Context

Audit G17: after the pure waves and SHAPE saw, four ANALOG waves still played a plain saw or sine.

## Higher Goal

The native core plays what the firmware plays.

## Acceptance Criteria

- [x] The four stages are modelled bit exact against the SHARC oracle.
- [x] Rust cores behind a default-off switch, tests, spec and research note.

## Out of Scope

Level rows of these waves, unison defaults, a default flip.

## Summary of Changes

`synth/fw_rare.rs`, `--synth-fw-rare-waves`, `tools/synth_stage_rare.py`, `tools/synth_stage_golden_rare.py`, spec 4.3, `docs/research/synth-stage-models-rare.md`.

---
# ns4-lyr2
title: Layer Init keeps the Global values and the synth and piano run options
status: completed
type: bug
priority: normal
created_at: 2026-12-23T00:00:00Z
updated_at: 2026-12-23T00:00:00Z
---

## Context
`Stage4Engine::layer_init` built fresh layers. The Global menu values they hold (fine tune, piano pedal noise and string resonance levels, the organ menu) and the synth and piano run options returned to their defaults. Two options that `FirmwareOptions` turns on by default (`fw_ladder_rate`, `fw_osc_pre_filter`) were lost without any flag. The standalone sends the options only at start-up. The plugin has no Layer Init.

## Higher Goal
A menu value or a switch stays as set until the user changes it.

## Acceptance Criteria
- [x] Tests fail without the change: the layers in `nord-core`, the live engine of the standalone in `nord-gui`
- [x] Layer Init keeps the Global values and every synth and piano run option
- [x] No allocation, lock or file read added to the audio callback

## Out of Scope
`--fx-defaults-firmware` on an initialised FX chain. Undo of a Layer Init still restores the Global values the snapshot held, so a fine tune changed after the init comes back old on the layers (seen in a probe; this was so before). Paste and Live slot recall were not checked.

## Summary of Changes
`synth/run_switches.rs` and `piano/run_switches.rs` (new, `keep_run_switches`), `engine/layer_init.rs` (also applies the Global settings again), `engine/tests_layer_init_keeps.rs`, specs `program-handoff.md` and `morph-and-zones.md`.

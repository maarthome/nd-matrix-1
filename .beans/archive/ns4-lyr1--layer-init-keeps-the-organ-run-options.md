---
# ns4-lyr1
title: Layer Init keeps the organ run options
status: completed
type: bug
priority: normal
created_at: 2026-12-23T00:00:00Z
updated_at: 2026-12-23T00:00:00Z
---

## Context
`Stage4Engine::layer_init` built a fresh `OrganLayer` and copied only some run options. The Farfisa, B3 Bass and B3 stage switches, exact Bass routines, percussion gain and envelope, tone source, key click, B3 tail, rotary drive law, organ level and rotary cabinet returned to their defaults. The standalone sends the firmware options only at start-up, so they stayed off. The plugin has no Layer Init.

## Higher Goal
A command line or firmware panel switch stays on until the user changes it.

## Acceptance Criteria
- [x] Tests fail without the change: the switches and stages in `nord-core`, the live engine of the standalone in `nord-gui`
- [x] Layer Init keeps every organ run option, and the stages keep playing
- [x] The swap on the audio thread makes 0 allocator calls, with the v1.66 update file and without one

## Out of Scope
Global menu values on a layer and the synth and piano run options, which Layer Init also resets.

## Summary of Changes
`organ/run_switches.rs` (new, `keep_run_switches`), `engine/layer_init.rs`, `organ/firmware_parts.rs` (an unreserved layer moves an installed stage too), tests, specs `program-handoff.md` and `morph-and-zones.md`.

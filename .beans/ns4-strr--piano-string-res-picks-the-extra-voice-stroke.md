---
# ns4-strr
title: 'Piano String Res as the firmware plays it: the stroke of the extra voice'
status: in-progress
type: task
priority: normal
created_at: 2026-12-23T00:00:00Z
updated_at: 2026-12-23T00:00:00Z
---

## Context

The engine's String Res runs 12 invented resonators (ns4-pdnr).

## Higher Goal

Port what the firmware does, as a default-off switch checked against it.

## Acceptance Criteria

- [x] Find what String Res changes in the voices
- [x] `--firmware-piano-string-res`, default off, checked against ARM levels
- [ ] Port `Piano String Res Level` (routine `0xC00C06D4`)
- [ ] Check for a DSP-side sympathetic resonance

## Out of Scope

Changing defaults.

## Summary of Changes

`NpnoLevel::voices_string_res`, `PianoLayer::firmware_string_res`, the render flag, research note and spec.

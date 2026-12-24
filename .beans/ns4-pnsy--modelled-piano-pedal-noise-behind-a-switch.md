---
# ns4-pnsy
title: 'Modelled piano pedal noise from published methods, behind a switch'
status: in-progress
type: task
priority: normal
created_at: 2026-12-23T00:00:00Z
updated_at: 2026-12-23T00:00:00Z
---

## Context

The pedal noise in `piano.rs` is filtered white noise with constants chosen without a reference. The `.npdl` recording of the hardware is not available.

## Higher Goal

A better sounding mechanical pedal noise, built from published methods or permissively licensed code.

## Acceptance Criteria

- [x] Survey methods and open source with licences
- [x] New module with body resonances, down/up character, speed, variation, stereo; no allocation on the audio path; tests
- [x] Opt-in switch, default render unchanged
- [x] WAVs old and new sent to the owner
- [ ] Owner decides by ear whether it becomes the default

## Out of Scope

The firmware trigger and the companion files (OQ91, ns4-pdnr).

## Summary of Changes

Draft PR #1392, decision D1392.

`piano/pedal_noise/`, `--modeled-pedal-noise`, spec section and `docs/research/piano-pedal-noise-synthesis.md`.

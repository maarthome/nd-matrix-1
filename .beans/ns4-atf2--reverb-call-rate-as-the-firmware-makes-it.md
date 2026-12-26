---
# ns4-atf2
title: 'Run the firmware reverb at the firmware call rate'
status: todo
type: bug
created_at: 2026-12-26T18:00:00Z
updated_at: 2026-12-26T18:00:00Z
---

## Context
The native reverb tail is twice as long as the LLE with its FX cores at the firmware rate (`docs/research/absolute-level-tail-filter-vs-lle.md` s3).

## Higher Goal
Reverb pre-delay and tail as the firmware plays them (OQ21b).

## Acceptance Criteria
- [ ] Synth reverb runs `0x120FDB` at twice the DSP frame rate, behind a switch
- [ ] Piano reverb runs a port of `0x1211C1`
- [ ] Impulse T60 and first echo against the LLE on every type
- [ ] 384 program sweep before and after

## Out of Scope
- A default change without the sweep and a decision

## Summary of Changes

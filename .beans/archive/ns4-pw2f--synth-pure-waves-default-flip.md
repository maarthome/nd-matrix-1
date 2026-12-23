---
# ns4-pw2f
title: 'Synth: default the firmware PURE and SYNC pulse waves'
status: completed
type: task
priority: normal
created_at: 2026-12-23T00:00:00Z
updated_at: 2026-12-23T00:00:00Z
parent: ns4-lle1
---

## Context
D1304 ported the PURE and SYNC pulse waves as opt-in until the D22 numbers existed (PR #1304).

## Higher Goal
Native core equal to the firmware by default where verified.

## Acceptance Criteria
- [x] Default on, `--legacy-synth-pure-waves` and `--legacy-all` turn it off, with tests
- [x] Before / after renders, D22 numbers and firmware validation base recorded (D1319)

## Out of Scope
Level rows, hardware recordings.

## Summary of Changes
`render_opts.rs` default and `firmware_all`; docs, D1319.

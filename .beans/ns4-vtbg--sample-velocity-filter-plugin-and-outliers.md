---
# ns4-vtbg
title: 'Sample velocity low-pass: load it in the plugin and trace the outlier programs'
status: todo
type: task
priority: normal
created_at: 2026-12-27T19:00:00Z
updated_at: 2026-12-28T18:00:00Z
---

## Context
D1894 turns the velocity low-pass on by default. The review of pull request 1894 found two gaps.

## Higher Goal
Sample programs respond to touch like the instrument, in every build.

## Acceptance Criteria
- [ ] The plugin loads the coefficient table when the OS update file is configured
- [ ] The programs farther from the LLE with the filter on (4 in 2.25 to 4.5 kHz, 2 in 4.5 to 18 kHz) and those still over 6 dB away are traced

## Out of Scope
Hardware comparison.

## Summary of Changes

## Triage 2026-12-28

Checked against main `7398e4a6`: still open. Left: Trace the outlier programs; confirm the plugin loads the table (it may with NS4_WAVE_TABLES, but not from a saved path; no plugin test found).

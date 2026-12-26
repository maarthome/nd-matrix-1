---
# ns4-hint
title: 'Hint line amounts and EQ read like the panel'
status: completed
type: bug
priority: normal
created_at: 2026-12-26T23:20:00Z
updated_at: 2026-12-26T23:20:00Z
---

## Context
[forum-three-programs-hardware-vs-models](../docs/research/forum-three-programs-hardware-vs-models.md) s4: the knobs of the modern UI were fixed, the hardware panel's OLED hint line still showed percent and rounded dB.

## Higher Goal
Show the values the instrument shows.

## Acceptance Criteria
- [x] Mod 1 / Mod 2 amount and reverb amount read 0.0 to 10.0, cut
- [x] EQ gains cut to one decimal from the low end

## Out of Scope
Other 0..10 knobs: that they use the truncating routine is not shown.

## Summary of Changes
`Fmt::TenCut`, `Fmt::DbCut`.

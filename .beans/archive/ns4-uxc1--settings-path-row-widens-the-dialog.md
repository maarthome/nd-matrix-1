---
# ns4-uxc1
title: 'Settings dialog: path rows widen the dialog past its header'
status: completed
type: bug
priority: normal
created_at: 2026-12-26T16:30:00Z
updated_at: 2026-12-26T16:30:00Z
---

## Context
The path field's inner margin was not counted, so the row was 14 px wider than its card: unequal cards and a header that stopped short.

## Higher Goal
A dialog that looks finished at any window size.

## Acceptance Criteria
- [x] A path row fits its card (`a_path_row_stays_inside_its_card`).

## Out of Scope
Other findings of the same UX pass (docs/research/gui-ux-audit-2.md).

## Summary of Changes
Field width accounts for the margin.

---
# ns4-uxc2
title: 'Settings menus show bare numbers where the display says Off or a unit'
status: completed
type: bug
priority: normal
created_at: 2026-12-26T16:30:00Z
updated_at: 2026-12-26T16:30:00Z
---

## Context
Channel 0 and bank -1 read as numbers; transpose, fine tune and dB levels had no unit.

## Higher Goal
Menu rows read like the instrument's display.

## Acceptance Criteria
- [x] Rows show the display's wording and parse it back (settings tests).

## Out of Scope
Other findings of the same UX pass (docs/research/gui-ux-audit-2.md).

## Summary of Changes
DragValue formatter and parser in settings.rs; half dB steps keep one decimal.

---
# ns4-uxc3
title: 'Preset browser opens on top of Guided Setup when a bank is named at start'
status: completed
type: bug
priority: normal
created_at: 2026-12-26T16:30:00Z
updated_at: 2026-12-26T16:30:00Z
---

## Context
Without an OS file the wizard opens; a bank on the command line also opened the browser, so two dialogs stacked.

## Higher Goal
One dialog at a time on first run.

## Acceptance Criteria
- [x] The browser stays closed while the wizard is up (main.rs test).

## Out of Scope
Other findings of the same UX pass (docs/research/gui-ux-audit-2.md).

## Summary of Changes
show_opened_backup checks the wizard.

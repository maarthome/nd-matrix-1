---
# ns4-vb7r
title: 'Audit VERIFIED baseline entries outside nord-core and nord-sharc'
status: in-progress
type: task
priority: high
created_at: 2026-12-26T23:20:00Z
updated_at: 2026-12-26T23:20:00Z
---

## Context
`tools/verified-baseline.txt` (PR 1729) lists VERIFIED tags that name no existing check.

## Higher Goal
Every VERIFIED tag is true and testable.

## Acceptance Criteria
- [ ] Every baseline entry outside `crates/nord-core` and `crates/nord-sharc` names a run check, or is retagged.
- [ ] Wrong values have their own draft fix PR with a regression test.
- [ ] Those lines are removed from the baseline.

## Out of Scope
`crates/nord-core`, `crates/nord-sharc`.

## Summary of Changes

---
# ns4-mnga
title: 'Close the gaps of the manual v1.6X audit'
status: todo
type: epic
priority: high
created_at: 2026-12-27T03:30:00Z
updated_at: 2026-12-27T03:30:00Z
---

## Context
[manual-audit-2026-12-27](../docs/research/manual-audit-2026-12-27.md): 1,346 behaviours; 486 tested, 109 untested, 589 partial, 129 missing, 33 hardware only. A second reading found 8 overstated `tested` rows without auditing all of them. The row list and its CI check are PR 1834.

## Higher Goal
Every behaviour in the manual works and has a test.

## Acceptance Criteria
- [ ] PR 1830 (Store whole program) and PR 1834 (matrix and CI check) merged
- [ ] Missing rows: one child bean per chapter, then closed
- [ ] Partial rows: the same
- [ ] Untested rows get a test
- [ ] `tested` rows confirmed to cover their behaviour

## Out of Scope
Rows that need the physical instrument.

## Summary of Changes

## Handover (2026-12-27, non-synth chapters)

State: one draft PR per chapter, none merged. Each child bean lists its open rows and why.

| Chapter | PR |
|---|---|
| Appendices | #1877 |
| MIDI | #1879 |
| Menus | #1880 (D1880 proposed: owner confirms Memory Protect On) |
| Program | #1890 |
| Effects | #1891 |
| Getting started | #1909 |
| Organ | #1919 |
| Piano | #1922 |
| Extern, Introduction, Overview | wrapping up when this was written; see open PRs |

Next steps:
- Review the PRs. They overlap in `docs/manual-features.tsv`, `docs/specs/midi-and-control.md`, `modern_ui` and with #1833, so expect conflicts: merge `main` into each and re-run the checks.
- Not started: a second pass over CC / NRPN, Store, Live Mode, Split, Num Pad, Prog View, preset browsing, Morph assign, Extern parameters and untested rows.
- Sample Editor rows (M03-03, M65-01 to M65-06) are left out: they need a new tool, for the owner to decide.

Commands: run "Checks before pushing" in `AGENTS.md`. Give each worktree its own `CARGO_TARGET_DIR`; a shared one served stale binaries. Rows left: `python3 tools/check_manual_features.py`.

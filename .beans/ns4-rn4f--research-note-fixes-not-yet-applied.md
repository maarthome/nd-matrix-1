---
# ns4-rn4f
title: Apply research-note fixes that nobody owns
status: completed
type: task
priority: normal
created_at: 2026-12-26T16:00:00Z
updated_at: 2026-12-26T16:00:00Z
---

## Context
The notes of PRs #1620, #1623, #1626, #1634 and #1636 list fixes that were not applied there.

## Higher Goal
No proven fix is lost between sessions.

## Acceptance Criteria
- [x] Every listed fix has a state: applied, taken elsewhere, or why not
- [x] Unowned, proven fixes applied

## Out of Scope
Files other sessions own (`organ/`, `synth/` except `sample_*`, `render_opts.rs`, voice allocation) and default flips that need the owner.

## Summary of Changes
State on main at `4c90019c`, 2026-12-26.

| Note (PR) | Fix | State |
|---|---|---|
| forum-resonance (#1620) | `--sample-pitch fw` by default | open: needs `render_opts.rs` (owned); #1663 extended the switch, not the default |
| | missing sample silent, not a saw | open: the branch is in `synth/render.rs` (owned); hardware behaviour ASSUMED |
| | B3 key click opt-in | open: `organ/` (owned) |
| | `convert --to-ns4p` keeps fields | done, #1654 |
| | trace Resonance synth C | research, not a fix |
| walkthrough (#1623) | key-up level | open: owner decision (D1594) |
| | Dyn Comp default | keep, no change |
| | D6 mono, sample release 1.45x | research, cause not traced |
| | mark D450 | done, #1667 |
| lead and pad (#1626) | stage unison default | open PR #1666 |
| | LP12, delay wet, reverb tail, Leslie | research, causes not traced or owned |
| two hardware clips (#1634) | B3 click from the firmware weight step | open: `organ/` (owned) |
| | pedal noise default, key-up sample | open: owner, or needs a hardware note |
| | sample layer censuses | measurement, not run |
| | organ reverb reach in the LLE | open: what the organ unit holds is not verified |
| three programs (#1636) | `--synth-fw-fm` default | open PR #1595 |
| | truncate panel values | open PR #1664 |
| | de-emphasis default | open: owner, and a hardware note of known velocity |
| | second library piano layer | applied: `lle_engine_run --library-layer-second` |
| | SMP IIR accelerator in the LLE | open, OQ74 |

The arpeggiator step law default (#1668) came from another note and is merged.

---
# ns4-ctrl
title: Every hardware control in the Modern UI
status: in-progress
type: epic
created_at: 2026-12-27T02:00:00Z
updated_at: 2026-12-28T18:00:00Z
parent: ns4-xc5n
---

## Context
The inventory has 0 `Unsupported` entries, but the Modern UI draws only part of the controls
([control-coverage](../docs/research/control-coverage.md)).

## Higher Goal
Every physical control and menu setting of the instrument exists in the Modern UI, reaches the
engine and is a host parameter where that makes sense.

## Acceptance Criteria
- [x] Table of control, UI, engine, binding and law source
- [x] Ratchet test with a baseline that only shrinks
- [x] Effects controls (all 50, 2026-12-27)
- [ ] Synth controls and OLED dials
- [x] Organ and Rotary controls (all 31 open entries, 2026-12-27)
- [ ] Piano controls
- [ ] Program, Split and Morph controls
- [x] Extern controls (no extern entry left in tools/control-baseline.txt)
- [ ] System menus
- [ ] Inventory gaps added to `crates/nord-panel`

## Out of Scope
Rear panel jacks, vendor art, the 14 inch layout (#1779).

## Summary of Changes

## Triage 2026-12-28

Checked against main `6706b85e`: still open. Left: control-baseline.txt still has 128 entries (Synth, Piano, Program/Split/Morph, menus, gaps); #1833 (alignment) is merged.

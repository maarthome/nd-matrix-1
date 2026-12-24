---
# ns4-srvc
title: 'Piano String Res: port the resonance voices of the ARM'
status: todo
type: task
created_at: 2026-12-24T19:00:00Z
updated_at: 2026-12-24T19:00:00Z
parent: ns4-trkb
---

## Context
The ARM resonance job is reachable once its DSP level read is answered (`piano-string-res.md` s5). It starts extra sample voices.

## Higher Goal
Replace the 12 invented resonators (223 factory programs).

## Acceptance Criteria
- [ ] The level word the DSP stores at `0x92772` is known (SMP oracle)
- [ ] Voice choice, record and level traced for single strikes over held keys
- [ ] Ported opt-in with tests; default render identical

## Out of Scope
Default flip.

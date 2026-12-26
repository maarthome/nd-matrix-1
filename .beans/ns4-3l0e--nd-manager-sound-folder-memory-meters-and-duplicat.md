---
# ns4-3l0e
title: 'nord-manager: sound folder, memory meters and duplicate finder (from kalvinviana/nd-4- PRs 3, 4, 6)'
status: in-progress
type: task
created_at: 2026-12-05T11:45:41Z
updated_at: 2026-12-26T23:30:00Z
parent: ns4-ndmg
---

## Context
Fork PRs kalvinviana/nd-4- #3 (sound folder, 2 GB / 1 GB meters, closest-size match, sound report), #4 (folder as installed packs, I..Z pack banks) and #6 (duplicate finder) were not brought yet.

## Higher Goal
Plan the physical keyboard within its memory.

## Acceptance Criteria
- [ ] Review #3 core part (nord-core cbin/sound_folder.rs, sound_names.rs) separately from UI (not done: the fork was not readable from the session; written from the bean title instead)
- [ ] Confirm memory unit (binary GB) against Nord Sound Manager
- [ ] Decide pack banks I..Z against the modern_ui bank model
- [ ] Port on top of the modern_ui, renumber decisions (fork used D277, main is past D281)

## Out of Scope
3D panel view (fork #5) and framed window / settings (fork #7): they overlap modern_ui.

## Summary of Changes
- Sound folder view, piano and sample memory meters, duplicate finder in `nord-manager`; core in `cbin/sound_{folder,memory,duplicates}.rs` (`docs/specs/library-manager.md` s7).
- Memory units and pack banks stay ASSUMED (OQ101); the Factory Restore sizes rule out decimal gigabytes.
- Ported to the manager window, not to `modern_ui`.

2026-12-26 sweep (corrected): the feature exists (`crates/nord-core/src/cbin/sound_{folder,memory,duplicates}.rs`, `crates/nord-manager/src/ui/{sound_folder,meters,duplicates}.rs`). Left, the four criteria: a review against fork PR #3 (the fork was not readable), the memory unit against Nord Sound Manager, the pack bank decision, and a `modern_ui` port (the views are in the manager window).

2026-12-26 sweep 2 (`main` @ `9cdbb32f`): **Actionable now.** Port the sound folder view, memory meters and duplicate finder from nord-manager onto the Modern UI (core already in cbin/sound_*.rs); or attach kalvinviana/nd-4- and review PR 3. Full remainder: Fork review (fork not readable), memory unit check in Nord Sound Manager, owner choice on pack banks, and the modern_ui port.

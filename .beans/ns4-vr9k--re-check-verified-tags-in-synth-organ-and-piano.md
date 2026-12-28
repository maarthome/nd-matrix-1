---
# ns4-vr9k
title: 'Re-check the VERIFIED tags in synth, organ and piano'
status: in-progress
type: task
priority: normal
created_at: 2026-12-27T00:30:00Z
updated_at: 2026-12-28T18:00:00Z
---

## Context
The owner does not trust that the VERIFIED tags under `crates/nord-core/src/{synth,organ,piano}/` are right.

## Higher Goal
Provenance tags can be trusted (`.agents/rules/provenance-in-code.md`).

## Acceptance Criteria
- [x] Every tag in scope has a verdict in `docs/research/verified-recheck-synth-organ-piano.md`
- [x] The organ, piano and synth PRs are merged
- [ ] Held spec wording and files that other PRs were changing are applied

## Out of Scope
Tags outside the three folders.

## Summary of Changes
Research note with one row per tag; draft PRs per area.

## Triage 2026-12-28

Checked against main `7398e4a6`: still open. Left: Some held wording from the verified-recheck branches is not applied (synth-engine.md, organ-engine.md, synth/voice_pool.rs).

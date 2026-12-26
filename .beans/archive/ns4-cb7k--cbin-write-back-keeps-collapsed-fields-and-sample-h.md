---
# ns4-cb7k
title: 'CBIN write-back: whole-field merge, 64 location names, sample header word'
status: completed
type: bug
priority: normal
created_at: 2026-12-24T00:00:00Z
updated_at: 2026-12-24T00:00:00Z
---

## Context
A review of `cbin/` found three interoperability bugs: the bit-level merge could save a value that decodes as neither the old nor the edited one, program names wrapped after location 47, and `.npno` / `.nsmp` headers lost the word at `0x14`.

## Higher Goal
Lossless `CBIN` round-tripping (AGENTS.md rule 5).

## Acceptance Criteria
- [x] An edit of a field holding a collapsed raw value decodes as the edited value (program and section preset)
- [x] Program names cover locations 0 to 63
- [x] A sample header re-serializes byte-identical at `0x14`
- [x] Each has a test that failed before the fix

## Out of Scope
`ns4 convert --to-ns4p` without a template (lives in `bin/ns4.rs`, touched by open PRs).

## Summary of Changes
`merge_fields` in `cbin/bitstream.rs`, `% 64` in the program name, `CbinHeader::schema_le`.

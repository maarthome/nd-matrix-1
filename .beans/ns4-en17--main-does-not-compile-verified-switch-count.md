---
# ns4-en17
title: 'main does not compile: ENGINE in render_opts_verified.rs has 17 entries, declared 16'
status: todo
type: bug
priority: critical
created_at: 2026-12-29T20:00:00Z
updated_at: 2026-12-29T20:00:00Z
---

## Context
`cargo test` fails with `E0308` at `crates/nord-core/src/render_opts_verified.rs:41` on `bb31649` and `fbc08ad5`. The Rust jobs of the CI run of `bb31649` failed. Likely two merged pull requests each added one entry (not verified). With the array length patched locally, three tests of the same module still fail because they expect 19 switches and there are 20 (`a_new_engine_and_the_default_options_have_every_switch_on`, `each_opt_out_turns_its_own_switch_off_and_names_itself`, `legacy_all_turns_every_switch_off`); the rest of the workspace tests pass at `fbc08ad5`.

## Higher Goal
`main` builds.

## Acceptance Criteria
- [ ] `cargo test --workspace --all-targets --all-features` compiles on `main`

## Out of Scope
Other CI failures.

## Summary of Changes
None yet.

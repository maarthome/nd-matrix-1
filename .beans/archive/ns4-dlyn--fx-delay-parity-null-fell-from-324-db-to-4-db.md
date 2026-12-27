---
# ns4-dlyn
title: 'fx_parity_null: the delay parity null fell from -324 dB to -4 dB'
status: completed
type: task
created_at: 2026-12-26T18:00:00Z
updated_at: 2026-12-26T18:00:00Z
parent: ns4-tg1t
---

**Context**: `fx_parity_null` on `main` @ `be066b4c` reads -7.8, -6.3 and -3.8 dB parity null for the three delay cases; on 2026-12-20 they read -326.9 to -324.4 dB ([lle-parity-census](../docs/research/lle-parity-census.md)).

**Higher Goal**: the census FX table states which side of the delay comparison moved.

**Acceptance Criteria**
- [x] The commit that moved the number is named.
- [x] Either the case in `crates/nord-tools/src/fx_cases.rs` models the current default, or the engine regression is fixed.

**Out of Scope**: default changes without D22 evidence.

## Summary of Changes

`769f3c05` (D1152, delay filter default) is the commit (bisect over `03826a60f..3eabae98~1`); a later default changed the wrong value again. The engine did not regress: the `delay-laws` model case now carries the filter, ping pong, loop latency, swing, feedback unit rate and pump clock law of the default. Parity -322.4 to -325.9 dB. Test `fx_cases::tests::the_delay_model_carries_the_delay_path_of_the_default_chain`.

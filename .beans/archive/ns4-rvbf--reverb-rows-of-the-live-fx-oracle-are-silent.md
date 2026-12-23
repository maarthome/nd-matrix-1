---
# ns4-rvbf
title: Reverb rows of the live FX oracle are silent
status: completed
type: bug
created_at: 2026-12-23T03:18:26Z
updated_at: 2026-12-23T03:56:15Z
parent: ns4-trkb
---

## Context
`sharc-fxlive` runs the SHARC+ FX image without `Core::sharc_plus`, so since D1160 the multi-tap reverb of `tools/fx_vs_oracle.py` (`RVBM-2` .. `RVBM-11`) returns silence, and a silent oracle scores `match`. PR 1238 fixed the same cause for `sharc-fx` only.

## Higher Goal
The oracle reproduces every committed pin, and a silent oracle cannot pass.

## Acceptance Criteria
- [x] `sharc-fxlive --cb-unsigned32`, passed for the `RVBM` families only, with a test that fails without the wiring
- [x] A silent oracle against a non-silent port output is not `match`, with a test
- [x] The `RVBM` rows reproduce `docs/research/data/fx-vs-oracle.csv`

## Out of Scope
Porting the SHARC+ bounds rule to the native reverb (owner decision, D1238).

## Summary of Changes
- `sharc-fxlive --cb-unsigned32`, set before the boot; `fx_vs_oracle.py` passes it for `RVBM` only.
- A silent oracle against a sounding port reads null depth 0.0 dB in `metrics()`.
- Checked with the v1.66 FX core 1 image: 326 of 326 committed cases run with unchanged levels and status; 16 `RVBM` rows move by at most 0.2 dB in null depth, so the CSV is not re-taken.

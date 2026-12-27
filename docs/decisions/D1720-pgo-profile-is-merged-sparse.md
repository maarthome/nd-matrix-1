### D1720. The PGO profile is merged sparse

- **Status:** proposed.
- **Decided by:** pending (owner).
- **Context:** The release profile (D1127) kept functions the training never ran with zero counts, and they were optimized as cold. The SHARC interpreter then ran 55 to 74 % slower than without PGO (EMPIRICAL, [release-lto-pgo](../research/release-lto-pgo.md)).
- **Decision:** `tools/pgo_release.py` merges the counters with `llvm-profdata merge --sparse`, so never-run functions are compiled as without PGO.
- **Why:** It removes most of the slowdown and keeps the `ns4` gain and output.
- **Alternatives:** train on the LLE with firmware (rejected: releases carry no firmware, D20); train on `lle_gates --synthetic` (rejected: the interpreter stayed about 30 % slower); keep zero counts (rejected: it penalizes every untrained path).
- **Impact:** `tools/pgo_release.py` and its test. Binary size of untrained code may change slightly. No sound change.

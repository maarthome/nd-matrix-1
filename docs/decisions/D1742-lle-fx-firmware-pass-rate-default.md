### D1742. The LLE runs the FX cores at the firmware pass rate by default

- **Status:** proposed
- **Decided by:** task of the orchestrating session (make firmware-backed LLE paths default, with an opt-out); the orchestrator reviews.
- **Context:** D1520 kept the firmware pass rate opt-in because some programs got worse. The regressions are explained: two hid part of a source gap at half rate, and one is the native `HP24`, an octave low on synth units ([lle-fx-defaults](../research/lle-fx-defaults.md)).
- **Decision:** with `--fx-routing firmware` the FX cores run at the firmware pass rate. `NS4_LLE_FX_FW_RATE=0` opts out. `lle_golden` keeps the half rate unless the variable asks, so no golden pin moves.
- **Why:** the call rate is VERIFIED from the firmware, and unit by unit the oracle at that rate agrees with the native port where the port has the right rate.
- **Alternatives:** keep opt-in (rejected: the default oracle is then wrong by an octave on synth effects); move `lle_golden` too (rejected: it is a regression harness and nothing is gained by new pins).
- **Impact:** every firmware routing oracle render with effects changes. Census stamps record the effective value. The 2:1 output step and the one tick timing between cores stay ASSUMED. Supersedes D1520.

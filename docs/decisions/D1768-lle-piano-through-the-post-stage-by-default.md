### D1768. The LLE plays the piano through the SMP post stage by default

- **Status:** proposed
- **Decided by:** not decided. The owner's flip rule is "pode ir dando flip no q for validado contra firmware" (flip what is validated against the firmware); the 384 program census has run on it ([lle-piano-post-stage](../research/lle-piano-post-stage.md)). The flip stays proposed because the default depends on the ASSUMED coefficient load length of the accelerator model (OQ95).
- **Context:** the piano reached the LLE only through a unity tap before the post stage, or with a gate write holding the filter bypassed. A closed gate is the playing state, and it reads the IIR accelerator's output ([lle-piano-post-stage](../research/lle-piano-post-stage.md)).
- **Decision:** `lle_engine_run` runs the sample DSP's IIR accelerator unless `NS4_LLE_IIR_ACCEL=0`. `--smp-gates` is removed. The census plays every piano through the post stage; `--piano-bus-tap` gives the former configuration, and To Rotary programs stay on the tap. `lle_golden` and the library default are unchanged.
- **Why:** without the model the firmware's own path is silent, which is certainly wrong. The gate write gives the same audio as the accelerator with the gates held open, so it was the path without the filter.
- **Alternatives:** keep `--smp-gates` (rejected: it skips the rocker filter); flip `lle_golden` too (rejected: it moves pins); wait for OQ95 (rejected: the oracle stays silent for piano until a hardware clip exists).
- **Impact:** the default oracle now depends on the ASSUMED coefficient load length (OQ95). Piano levels of earlier runs are not comparable. Supersedes D1575 and the opt-in of D1275 for `lle_engine_run`.

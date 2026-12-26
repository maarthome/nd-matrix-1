### D1710. The golden harness reads the SMP ring when the IIR accelerator is on

- **Status:** accepted
- **Decided by:** Claude (session on bean ns4-d83b)
- **Context:** The LLE heard the piano through a stand-in that read the voice bus, because the post stage ring went silent once the ARM set the four gate words to 0. The post stage turns out to crossfade each layer between the voice mix (1.0) and the output of the IIR accelerator (0.0), and the accelerator is off by default (D1275).
- **Decision:** With `NS4_LLE_IIR_ACCEL=1`, `lle_golden` reads the ring, with no bus tap. `NS4_LLE_SMP_TAP` still names a tap by hand. The accelerator stays off by default, so no pin and no default changes.
- **Why:** The ring equals the filtered pair `DM(0xB2053)` to -114 dB and carries the dry path while a gate is open, which a fixed tap cannot ([smp-gate-job](../research/smp-gate-job.md) s7).
- **Alternatives:** (a) Turn the accelerator on by default: changes the golden pins and the live LLE, and the model is from the hardware manual, not silicon, so the owner decides. (b) Keep tapping `0xB2053`: skips the post stage.
- **Impact:** Pins written with the accelerator on and no hand tap get another fingerprint. `lle_engine_run` and the live LLE are unchanged; `--smp-gates` there plays the unfiltered voice mix.

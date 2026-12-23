### D1273. Synth Osc Ctrl follows the firmware law behind an opt-in switch

- **Status:** proposed 2026-12-23 (decided when the PR is merged)
- **Decided by:** the task asked for default-off switches verified against the firmware; the merge decides, and the owner decides any default flip.
- **Context:** ORG core 2 builds the Osc Ctrl words of each voice from the knob, the LFO and the oscillator envelope. The engine used the knob alone on the modelled stages, held Shape square at 0.5 and put assumed factors on FM and WAVE ([synth-osc-ctrl-law](../research/synth-osc-ctrl-law.md)).
- **Decision:** `--synth-fw-osc-ctrl` (`SynthLayer::fw_osc_ctrl`, off) gives the firmware law to the oscillators whose stage reads it ([synth-engine](../specs/synth-engine.md) s4.9). Stages that never read the word keep ignoring it.
- **Why:** The law is measured in the oracle (7 cases, worst error 7.8e-6) and needs no new firmware data. It changes factory sound, so it stays off until a default flip is approved (D22).
- **Alternatives:** Flip the default now (rejected: no guard numbers, no hardware recording). Route the LFO to Osc Ctrl on samples and Misc 0 / 1 (rejected: those stages never read the word). Keep the assumed 0.4 / 0.5 factors on FM under the switch (rejected: the FM stage reads the same word).
- **Impact:** `synth/fw_osc_ctrl.rs`, `synth/render.rs`, `fw_stages/laws.rs`, `render_opts.rs`, `sweep_flags.rs`, `tools/synth_osc_ctrl_law.py`; spec s4.9. Default render unchanged. The envelope velocity factor `G / 128` on this destination is verified ([synth-velocity](../research/synth-velocity.md) s8). Still assumed: zero second offsets `DM(0xC271A)` / `DM(0xC271C)`.

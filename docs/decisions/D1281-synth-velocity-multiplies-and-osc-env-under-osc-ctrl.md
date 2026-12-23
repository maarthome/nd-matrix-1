### D1281. The velocity multiplies are VERIFIED; G/128 under Osc Ctrl is opt-in

- **Status:** proposed 2026-12-23 (decided when the PR is merged)
- **Decided by:** the owner asked to settle the multiply of `V` and `kOscEnvVel` and to port behind a default-off switch; the merge decides.
- **Context:** D104 and D142 left the multiply of `V` in the voice ASSUMED and `kOscEnvVel` not isolated; D222 settled it for Env To Pitch only. With the recall of a real program the SHARC oracle sounds: `V` is a linear gain after the filter, `F` scales the filter envelope depth, and `kOscEnvVel` scales the oscillator envelope by `G / 128` under Osc Ctrl too. The core used the linear velocity there ([synth-velocity](../research/synth-velocity.md) s8).
- **Decision:** `V` and `F` are tagged VERIFIED with no code change. `--synth-osc-ctrl-env-velocity` (`SynthLayer::osc_ctrl_env_fw_velocity`, off) applies `G / 128` under Osc Ctrl.
- **Why:** D22: it changes the timbre of factory layers that use the oscillator envelope on Osc Ctrl with velocity, so it needs approval.
- **Alternatives:** Change the default at once (rejected: no listening check). Reuse `--synth-osc-env-morph`, the Env To Pitch switch (rejected: it is on by default, so this would change default audio). Also change the Osc Ctrl depth and sustain of the envelope (rejected: separate laws, not asked, their mapping in the core is per oscillator model).
- **Impact:** `synth/{render,mod,fw_velocity}.rs`, `render_opts.rs`, `sweep_flags.rs`, `tools/synth_velocity_apply.py`; [synth-engine](../specs/synth-engine.md), ROADMAP. Default render unchanged.

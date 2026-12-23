### D1329. The organ Octave Shift limit by key zone is opt-in (`--organ-octave-limit`)

- **Status:** accepted 2026-12-23
- **Decided by:** the session of PR #1329, under the owner's delegation; the owner reviews.
- **Context:** The firmware limits the organ Octave Shift by the layer's key zone (`0xC01B0F6C`); the native engine played the stored value. 1 of 384 factory programs is affected (`B3 Dual Samba`, 19.7 to 8.2 dB dry colour against the LLE at note 60).
- **Decision:** `--organ-octave-limit` ports the rule; default off.
- **Why:** the rule and its inputs are VERIFIED against the ARM, but D22 also asks for the default render and goldens to be re-baselined on the owner's say; the task asked for a bit identical default.
- **Alternatives:** make it the default now (rejected: changes the sound of a program without the owner); clamp at program load only (rejected: panel split edits would not follow).
- **Impact:** `engine/zone_octave.rs`, `organ/`, `render_opts.rs`; no golden moves; the piano and synth layers are unchanged.

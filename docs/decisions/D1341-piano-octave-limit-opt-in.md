### D1341. The piano Octave Shift limit by key zone is opt-in (`--piano-octave-limit`)

- **Status:** accepted 2026-12-23
- **Decided by:** the session of PR #1341, under the owner's delegation; the owner reviews.
- **Context:** The firmware limits the piano Octave Shift with the same routine as the organ (`0xC01B0F6C`, class 1); the native piano played the stored value. 0 of 384 factory programs are affected.
- **Decision:** `--piano-octave-limit`, a switch of its own, default off.
- **Why:** one switch per section, like `--synth-octave-limit`, so the merged organ switch keeps its meaning; D22 keeps the default.
- **Alternatives:** widen `--organ-octave-limit` to the piano (rejected: the name would be wrong and its behaviour would change); make it the default (left to the owner: it changes what user programs with a shift outside the zone limit play).
- **Impact:** `engine/zone_octave.rs`, `piano.rs`, `render_opts.rs`; no golden moves.

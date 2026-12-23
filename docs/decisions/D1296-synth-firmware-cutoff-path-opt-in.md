### D1296. The firmware synth filter cutoff path is one switch, opt-in until the clip guard runs

- **Status:** proposed
- **Decided by:** this session, on the task relayed for the owner; the owner decides any default flip.
- **Context:** The default strip chain reaches the cutoff through the idle ramp and through fitted row, type and SUPER LP24 factors ([synth-fw-cutoff](../research/synth-fw-cutoff.md)).
- **Decision:** `--synth-fw-cutoff` (`SynthLayer::fw_cutoff`, default off) plays the knob word corner, the envelope and LFO in semitones and every fitted cutoff factor at 1.
- **Why:** The static corner equals the full LLE within 0.1 cent at five knobs. The 17-clip D22 guard was not run, so the default does not move.
- **Alternatives:** Make it the default with an opt-out (rejected: no clip numbers). Refit the factors on top of the firmware path (rejected: a fit is not evidence).
- **Impact:** Default renders unchanged. `--synth-knob-words` and `--synth-fw-env-law` stay as they are.

### D1706. Mono Low and High priority return only within 80 ms

- **Status:** proposed 2026-12-26 (accepted when pull request 1706 is merged)
- **Decided by:** repo owner ("pode ir dando flip no q for validado contra firmware"); the application to this switch is the implementing agent's.
- **Context:** under priority Low or High the ARM returns to a held key only if it was pressed less than 80 ms before the release; the engine returned whatever its age ([synth-voice-mode](../research/synth-voice-mode.md) section 2.1, bean `ns4-smlo`).
- **Decision:** on by default (`SynthLayer::mono_hold_window`); `--legacy-synth-mono-hold-window` and `--legacy-all` restore the old return. Priority Off is unchanged.
- **Why:** VERIFIED on the ARM (listing `0xC01DBD20` / `0xC01DBDFC` and a run).
- **Alternatives:** keep it opt-in (rejected: the rule is verified); record the difference as intended (rejected: no reason to differ).
- **Impact:** a Low or High layer releases where it used to return, when the other key is older than 80 ms. ASSUMED: a release caused by a pedal lift follows the same window (same handler; the pedal runs used events closer than 80 ms). Why the firmware has the window is not known. Renders and the 384 program sweep are in pull request 1706.

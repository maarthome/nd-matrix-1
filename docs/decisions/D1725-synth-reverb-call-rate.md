### D1725. The synth reverb runs as often as the firmware calls it; the piano 2-frame routine is opt-in

- **Status:** proposed (decided when the pull request is merged)
- **Decided by:** repo owner ("pode ir dando flip no q for validado contra firmware"), applied by the agent
- **Context:** The native core ran the 4-frame reverb routine once per 4 frames at `F`. The firmware calls a reverb stage once per DSP pass for every unit: 4 frames at `2F` on a synth unit, the 2-frame routine `0x1211C1` at `F` on a piano unit. The native synth tail was up to 82 % longer than the LLE's ([reverb-call-rate](../research/reverb-call-rate.md)).
- **Decision:** `FirmwareFx::reverb_call_rate` is on (synth layers, and the GLOBAL reverb when its source is a synth layer); `--legacy-reverb-call-rate`, `--legacy-fx-ports` and `--legacy-all` turn it off. `FirmwareFx::reverb_piano_routine` (`--fx-reverb-piano-routine`) stays opt-in. Organ layers are unchanged.
- **Why:** the synth tail matches the LLE within 8 % on all twelve types. The piano routine matches the oracle word for word, but no piano render can confirm it.
- **Alternatives:** flip both (rejected: the piano comparison does not agree and cannot be explained); run the whole synth chain at `2F` (rejected: every synth stage would move); tune the decay words (rejected: the words are the ARM's).
- **Impact:** every program with a reverb on a synth layer has a shorter, more distinct tail; the reverb core runs twice as often on those layers; 384 programs: 0 NaN or silent, 8 move 1 dB or more in RMS, none 3 dB; golden `engine` peak 0.755850 to 0.701438, rms 0.157078 to 0.140456.

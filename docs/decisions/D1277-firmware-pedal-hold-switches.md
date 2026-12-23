### D1277. The firmware pedal hold for organ and synth layers is opt-in

- **Status:** accepted
- **Decided by:** agent (opt-in only, D22)
- **Context:** the ARM holds released keys itself: the half pedal holds, sostenuto holds and latches a full sustain pedal, and a re-strike takes a new voice ([synth-sustped](../research/synth-sustped.md) s5).
- **Decision:** add `--firmware-sustain-hold` and, separately, `--firmware-synth-restrike`; keep the defaults.
- **Why:** the behaviour is run on the ARM, but no hardware recording exists, and a new voice per strike steals sooner with 16 voices a layer.
- **Alternatives:** put the half pedal under the default `firmware_cc64` law (changes the GUI and plugin without approval); one switch for all three (ties the stealing risk to the hold).
- **Impact:** behaviour is unchanged with both off, except that PANIC now releases the notes a pedal had deferred (they used to sound on until the pedal lift). Turning SUSTPED off drops a layer's sostenuto capture and latch. A default flip needs the owner's approval.

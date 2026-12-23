### D1283. The firmware's Mono key return is opt-in; envelope behaviour is unchanged

- **Status:** accepted
- **Decided by:** agent (opt-in only, D22)
- **Context:** with priority off the ARM returns to the previously pressed held key and keeps the last pressed key's velocity; the engine returns to the highest held key. Mono and Legato differ for the DSP only by strip word 36, read by the glide block ([synth-voice-mode](../research/synth-voice-mode.md)).
- **Decision:** add `--synth-mono-return-law`; keep the default. Do not change which notes restart an envelope.
- **Why:** the return rule is measured, but no hardware recording compares it. The envelope start on a key update was not found on the DSP, so a change there would be a guess.
- **Alternatives:** enable by default (no D22 comparison); make Mono keep envelopes running like Legato, because the ARM sends the same words for both (an inference, not a measurement).
- **Impact:** default renders unchanged. A default flip needs the comparison and the owner's approval. Mono retrigger stays open.

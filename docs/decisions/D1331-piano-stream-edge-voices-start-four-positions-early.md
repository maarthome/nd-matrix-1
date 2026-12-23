### D1331. Piano stream edge voices start four positions early

- **Status:** proposed 2026-12-23 (decided when the PR is merged)
- **Decided by:** the orchestrating session asked for the start counter to be checked against the LLE and the port fixed if needed; the merge decides. A default flip needs the owner separately (D22).
- **Context:** `--piano-stream-edges` (D1247) started a voice at position 0 because the counter a voice starts with had not been observed.
- **Decision:** Under `--piano-stream-edges`, note and key-up voices of a `.npno` stroke with a record history start at position -4. The switch stays off by default.
- **Why:** In the emulated ARM and sample chip the ARM writes no counter, phase or history offset, the chip clears all three, and its voice bus matches the model with a first counter of 0 and not of 4 (`tools/arm_smp_start.py`, [piano-stream-edges](../research/piano-stream-edges.md) s4).
- **Alternatives:** A separate switch (rejected: it is the same stream edge rule, and the position 0 start is not what the hardware does); on by default (rejected: no owner approval).
- **Impact:** `piano/stream_edge.rs`, `piano.rs`, `piano/extra_voice.rs`, `tools/arm_smp_start.py`; [piano-engine](../specs/piano-engine.md), ROADMAP. With the switch on every such voice arrives about 0.11 ms later at the root pitch.

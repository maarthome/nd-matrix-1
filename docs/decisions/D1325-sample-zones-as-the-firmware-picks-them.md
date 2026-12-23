### D1325. Sample zones are read and picked as the firmware does

- **Status:** proposed 2026-12-23 (decided when the PR is merged)
- **Decided by:** task from the coordinating session of the repository owner's synth work; the merge decides.
- **Context:** the SAMPLES pitch census against the LLE ([sample-pitch-census](../research/sample-pitch-census.md)) found zones the native engine did not have, and a different zone on layers with an octave shift.
- **Decision:** `\0map` zone records are read from `0x526` after the `u16` count at `0x524`, stroke id 0 included, for every engine path. With `sample_pitch_fw`, a new voice picks its zone and table entry by the key with the sounding layer octave. The `--sample-pitch` default does not move.
- **Why:** the ARM sends the zone words of these records for that key; 916 of 917 voices without Unison use the same zone, 904 are within 0.02 cents.
- **Alternatives:** put the parser fix behind a switch (rejected: it corrects how a file is read, and the old read drops a zone). Pick the zone by the shifted key by default too (rejected: the default pitch law is equal temperament and waits for its own flip).
- **Impact:** the default render changes on the keys of the lowest zone of 35 of the 103 factory samples measured, which now play their own recording (15 of 384 factory programs change, [sample-pitch-census](../research/sample-pitch-census.md) section 7). Renders with `--sample-pitch fw` also change on layers with an octave shift.

### D1261. The B3 stage can run the firmware vibrato / chorus scanner of the program's type, opt-in (`--b3-scanner on`)

- **Status:** proposed 2026-12-23 (decided when the PR is merged)
- **Decided by:** the owner asked for the organ vibrato / chorus against the firmware; the merge decides.
- **Context:** The native scanner is our own model. The ARM programs the scanner of the B3 processor `0x121E2B` from tables of its image, per type, after a short mute ([organ-scanner-firmware](../research/organ-scanner-firmware.md)).
- **Decision:** `--b3-scanner on` (default off) makes the B3 processor stage write the words of the layer's type and skip the native model. The tables are read from the user's OS update file.
- **Why:** The stage already runs the processor bit exact; only the words were missing. No recording of the instrument exists to justify a default change (D22).
- **Alternatives:** On by default with the stage (rejected: changes the output of an existing option); fit the native model to the firmware scanner (rejected: an approximation of code we can run); commit the tables (rejected: D128).
- **Impact:** `organ/b3_scanner.rs`, `b3_fw_stage.rs`, `b3_bass_fw/image.rs`, `render_opts.rs`, `tools/organ_b3_scanner.py`; [organ-engine](../specs/organ-engine.md), ROADMAP.

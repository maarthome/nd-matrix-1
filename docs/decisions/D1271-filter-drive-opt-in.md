### D1271. The firmware Filter Drive stage is opt-in

- **Status:** accepted
- **Decided by:** agent (opt-in only, D22)
- **Context:** the strip chain ignores Filter Drive; the firmware runs a gain, saturator and level stage after the filter ([synth-filter-drive](../research/synth-filter-drive.md)).
- **Decision:** add `--synth-filter-drive`; keep the default. Port the table as a fitted curve.
- **Why:** the stage also changes Drive 0, and no audio has been compared. The table is firmware data (D128).
- **Alternatives:** enable by default (no D22 numbers); copy the table (not allowed); load it at run time (more wiring for an error below 0.0025).
- **Impact:** default renders unchanged. With the switch, most strip-chain programs change.

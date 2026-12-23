### D1262. Firmware String Res is an opt-in stroke choice

- **Status:** accepted
- **Decided by:** user (asked for the port as a default-off switch)
- **Context:** The engine runs 12 invented resonators for String Res. The v1.66 firmware uses the switch to pick the extra voice's stroke ([piano-string-res](../research/piano-string-res.md)).
- **Decision:** `--firmware-piano-string-res` plays that choice and silences the resonators. Default off; not part of `--firmware-all`.
- **Why:** The stroke choice matches the ARM level calls; the level menu is not traced, so the default stays.
- **Alternatives:** Keep the resonators on top of the stroke choice (mixes invented and firmware behaviour); flip the default (not asked).
- **Impact:** Default render unchanged. Under the switch `String Res Level` has no effect.

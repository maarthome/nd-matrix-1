### D1346. The PUMP tempo edit and the To Rotary FX recall need no port

- **Status:** accepted.
- **Decided by:** research task.
- **Context:** OQ36 left the runtime tempo edit and the second PNO accumulator open; a D135 follow-up asked what a `To Rotary` recall installs on the FX chip.
- **Decision:** no engine change. `--pump-clock-law` keeps its behaviour (a tempo edit changes the slope only). Nothing of the second accumulator is added to Mod 1. No Leslie stage is added to the FX chain for amp type 7.
- **Why:** the ARM stores the clock word again on a tempo change and nothing else ([pump-clock-writer](../research/pump-clock-writer.md) s6); the second accumulator does not follow the Master Clock and the PUMP does not read it; the FX chip receives its own amp chain words and no Leslie routine ([amp-types-789](../research/amp-types-789.md) s10).
- **Alternatives:** port the second accumulator as a free running word (rejected: no known consumer in the effects); replay the type 7 chain on the FX chip (rejected: D195 already assessed those words, and there is no Leslie module to replay).
- **Impact:** `tools/arm_pump_clock.py edit`, `tools/arm_amp_type_messages.py`, docs. Renders unchanged.

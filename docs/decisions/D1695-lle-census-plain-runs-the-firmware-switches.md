### D1695. The LLE parity census `plain` config runs the firmware routing and stage pools

- **Status:** accepted
- **Decided by:** the bean task for `ns4-xic0` and `ns4-tg1t` (measurement tool only; no default of the emulator changes).
- **Context:** the census `plain` config used the `lle_golden` defaults, where organ Vox is silent at the host and the B3 lane reads 4.2 dB away from the `route` stand-ins because the FX stages are not installed ([lle-parity-census](../research/lle-parity-census.md)).
- **Decision:** `plain` sets `FW_ENV` (firmware routing, served stage pools, firmware FX rate and FIR, PNO FIR accelerator, Master Clock). `--golden-routing` runs the old config. The `lle_golden` defaults stay as they are.
- **Why:** each switch is the firmware's own wiring or a model of its hardware, and with them the ARM installs the program's stages itself, with no stand-in.
- **Alternatives:** make the switches default in `lle_golden` (rejected here: it moves every golden pin and belongs to the engine owner); keep the golden defaults (rejected: the host numbers then carry no program FX).
- **Impact:** `tools/lle_parity_census.py`, `tools/lle_parity_lanes.py`, the census note and `lle-parity-census-fw.json`. No render of the emulator changes. Organ lanes, native minus LLE held RMS (dB), `plain` from the switches without the served pools (the earlier 2026-12-26 config) to with them: B3 -0.3 to -4.4, Vox -6.1 to -4.9, Farfisa 5.8 to 5.2, Pipe -9.1 to -8.9.

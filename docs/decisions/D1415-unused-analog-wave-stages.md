### D1415. The four unused ANALOG wave stages are ported behind an opt-in switch

- **Status:** accepted
- **Decided by:** the owner (2026-12-23: port what is still unported, opt-in)
- **Context:** SUB OSC 1 and 2, SYNC 0 and SHAPE SINE 6 played a plain saw or sine (audit G17). No factory program selects them.
- **Decision:** `--synth-fw-rare-waves` plays their firmware stages (`synth/fw_rare.rs`). Off by default.
- **Why:** the Python models equal the SHARC oracle word for word ([synth-stage-models-rare](../research/synth-stage-models-rare.md)), so the stand-ins are known to differ from the firmware.
- **Alternatives:** replace the stand-ins by default (flips are decided separately); leave them (a user program with one of these waves sounds wrong).
- **Impact:** default renders unchanged. The level row of the four waves is ASSUMED. With the switch on, Unison needs `--synth-stage-unison`.

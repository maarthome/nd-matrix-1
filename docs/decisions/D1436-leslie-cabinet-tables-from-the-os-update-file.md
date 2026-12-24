### D1436. The Leslie cabinet tables load from the OS update file; no input scale is added

- **Status:** accepted
- **Decided by:** task from the repository owner (firmware Leslie parity, bean ns4-cgm4).
- **Context:** D306 loads the 370 tap cabinet tail from a file made out of a boot capture. The ARM holds both cabinets as tables in `bank0_CODE` ([leslie-cab-tables](../research/leslie-cab-tables.md)). Against the LLE, the tail takes the median insertion gain gap from 5.5 to 0.4 dB over 18 factory rotary programs. The high drive programs still differ because the organ level entering the processor differs from the firmware by program.
- **Decision:** (1) `NS4_LESLIE_TAIL` also accepts the user's OS update file (v1.66, v1.68); `fx/fw_leslie_cab.rs` reads the tables at run time and checks each by FNV-1a. (2) It stays opt-in: setting `NS4_WAVE_TABLES` alone does not turn the tail on. (3) No scale on the processor input and no change to `--leslie-drive`.
- **Why:** The tables match the boot log bit for bit, so the tail needs no capture. The input level ratio is 0.8 to 2.9, so one scale would be a fit, and the organ level law belongs to the organ code.
- **Alternatives:** Turn the tail on whenever `NS4_WAVE_TABLES` is set (rejected: changes existing `--leslie firmware` renders). Commit the tables (rejected: D128). Fit an input scale to the drive programs (rejected: not one constant).
- **Impact:** `fx/fw_leslie_cab.rs`, `fx/fw_leslie_tail.rs`, `tools/arm_leslie_cab.py`, docs. No default render changes.

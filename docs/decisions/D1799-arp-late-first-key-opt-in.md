### D1799. The arpeggiator's late first key is opt-in

- **Status:** proposed
- **Decided by:** agent (the owner decides by merging the pull request)
- **Context:** The ARM plays a grid step that a first key missed by less than 10 ms ([arp-late-key](../research/arp-late-key.md)). The native arpeggiator waited for the next step. The step law it sits under is the default ([D1668](D1668-the-firmware-arpeggiator-step-law-is-the-default.md)).
- **Decision:** port it behind `--synth-arp-late-key`, off by default.
- **Why:** [D22](D022-opt-in-firmware-paths-in-nord-core-defaults-change-only-when.md): new firmware behaviour enters behind a switch. The ARM run covers the window and the modes; no hardware recording compares it.
- **Alternatives:** on by default under the step law (the ARM evidence may justify it; a one line change).
- **Impact:** no default render changes. `arp_late_key.csv` is read by the native tests and by `tools/arm_arp_late_key.py --check`.

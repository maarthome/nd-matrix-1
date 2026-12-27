### D1880. Memory Protect blocks Save in the standalone app, and Reset All keeps per-program settings

- **Status:** accepted
- **Decided by:** the agent; the project owner can change it in review.
- **Context:** Memory Protect is shown as On by default, but the Modern UI Save window never read it. Reset All Settings also reset Aux KB, Extern, bus assignments and Program Levels, which the manual stores with the program.
- **Decision:** While Memory Protect is on, the standalone app disables the Save window's store buttons and refuses the browser's overwrite, and says where to turn it off. The plugin is not gated. Reset All skips the items the instrument stores with the program. Menu values are still not written to program files.
- **Why:** The default is On in the manual (p.57) and in the firmware registry (`Edt_Sys_kMemProtect`, [arm-edit-params.csv](../research/arm-edit-params.csv)). The switch in Settings, System is the opt-out. The plugin's presets live in the DAW project, not in instrument memory.
- **Alternatives:** Block only after the user switches it on (the switch would show On and protect nothing); gate the plugin too (a new refusal inside DAW projects); write the per-program settings at derived bit positions (unverified, OQ108).
- **Impact:** A fresh standalone install must switch Memory Protect off once before Save works. `modern_ui/program_store.rs`, `overlays/save.rs`, `overlays/browser.rs`, `panel/ui_state/menu.rs`, `nord-panel/src/menus/mod.rs`. Spec `midi-and-control.md`.

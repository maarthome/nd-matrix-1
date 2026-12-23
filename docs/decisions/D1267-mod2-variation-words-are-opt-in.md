### D1267. The Flanger and Vibe variations get the firmware's words behind a switch

- **Status:** proposed 2026-12-23 (decided when the PR is merged)
- **Decided by:** the owner asked for the Vibe variation port behind a default-off switch; the merge decides.
- **Context:** The port built `kFx2Type` 3 and 7 from the words of types 2 and 6. The ARM only sends words that differ from its shadow copy, so the captures used for the port did not show the variations' own words. The firmware holds them: type 7 makes both filters of the output loop constants (flat, no delayed copy), and type 3 clears `c[-3]` (mono). 32 factory programs use type 7, 4 use type 3. Evidence: [fx-mod2-variations](../research/fx-mod2-variations.md).
- **Decision:** `--fx-mod2-variation-words` (`FirmwareFx::mod2_variation_words`, off, not in `ALL`) writes these words for types 3 and 7. It only acts together with `--fx-mod2`. The Flanger words are under the same switch.
- **Why:** D22: an audible change needs a switch until the owner flips it. The port with the switch on nulls against the SHARC oracle (-65.1 dB type 3, -120.6 dB type 7; without it -1.9 and -9.2 dB). One switch, because both are the same error with the same evidence.
- **Alternatives:** Fix the two types in place (rejected: changes default audio of firmware-mode renders without approval). Two switches (rejected: no case where the owner would want one firmware word set and not the other).
- **Impact:** `fx/{firmware_fx,fw_vibe_stage,fw_mod2_law_stage,modulation}.rs`, `render_opts.rs`, `fx_live_native --variation-words`, `tools/fx_mod2_variation.py`; [effects-and-routing](../specs/effects-and-routing.md), ROADMAP, OQ21. Default render unchanged.

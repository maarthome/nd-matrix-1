### D1288. The compressor runs after the amp; `compressor_first` is refuted; the Fast words are verified

- **Status:** proposed (accepted on merge).
- **Decided by:** pending owner review.
- **Context:** The census listed the compressor position and rate as assumed (D215, `compressor_first`) and Compressor Fast as ignored (D362, `compressor_response`).
- **Decision:** (1) The engine order (amp / EQ, compressor, delay, reverb) stays and is `VERIFIED`. `compressor_first` stays opt-in as a diagnostic and is not a default candidate. (2) `compressor_response` is validated and ready for default; the flip itself is left to the flip batches. (3) No port behaviour changes.
- **Why:** The ARM links the compressor stage after the amp / EQ stage in 5 factory programs. The ARM writes the Fast words when the file bit is set, and the port nulls against the SHARC oracle at -110 to -120 dB with them, against -28 to -31 dB without ([fx-compressor-validate](../research/fx-compressor-validate.md)).
- **Alternatives:** Flip `compressor_first` because it matches clip A:25 better (rejected: it is not what the firmware does, so the floor has another cause). Keep the Fast polarity `ASSUMED` until a hardware clip (rejected: the recall fixes bit to words).
- **Impact:** `tools/fx_stage_order.py`, `fx_compressor_row.py chain --fast`, `fx_live_native comp --comp-fast`, provenance comments in `firmware_fx.rs` and `fw_map.rs`, `specs/effects-and-routing.md`. Default render unchanged.

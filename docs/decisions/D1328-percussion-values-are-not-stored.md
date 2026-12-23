### D1328. Percussion and chord words are not stored

- **Status:** accepted
- **Decided by:** coordinating session's task after D1327b, applying the owner's rule that no firmware table is tracked
- **Context:** `b3_perc_fw.rs` held the percussion weights and carriers as constants, the percussion and Bass key CSVs held the same kind of values, and `b3-fw-chord-delta.csv` held sums of the key taper and percussion tables ([D1327b](D1327b-b3-key-table-holds-positions-only.md)).
- **Decision:** Those values are removed. The percussion weights are read from the user's OS update file (`b3_perc_weights.rs`, already the runtime path), and the chord's window, `G` and carrier words are computed from it in tests (`organ/b3_fw_chord_words.rs`). The CSVs keep positions only. The unused Bass weight table `b3_bass_keys.rs` is deleted. Tests keep one FNV check value per captured set.
- **Why:** D20, D128. Only tests used the stored values, so no render changes.
- **Alternatives:** Keep them as derived data (they are tables in another encoding). Rewrite the Git history (the owner's call).
- **Impact:** Comparisons with the capture skip without the OS file. The former values stay in Git history. Other captured key-down files with such values are still tracked and are a separate decision.

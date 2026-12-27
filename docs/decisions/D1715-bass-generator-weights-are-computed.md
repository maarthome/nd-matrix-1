### D1715. The B3 Bass generator weights are computed, not stored

- **Status:** accepted
- **Decided by:** bean `ns4-u8o2` session, under D128
- **Context:** `bass-gen-weights.csv` stored 935 generator weight words captured from the ARM. `gen_weight` already computes each of them from tables of the user's update file, and both readers (the opt-in Bass stage and the percussion output path) exist only with that file.
- **Decision:** The CSV keeps the writes per wheel and key. `organ/b3_bass_gen.rs` computes the words at setup time. A file-gated test pins the FNV-1a 64 of the removed words.
- **Why:** D20, D128. Renders are bit identical with the file (OS v1.66 and v1.68) and unchanged without it.
- **Alternatives:** Keep the words (firmware values). Capture them at first run (the ARM harness is not part of the product).
- **Impact:** The percussion key weights now also need the Bass allocator tables of the same file; both known OS versions hold them. CI, which has no update file, checks the rule on synthetic tables and no longer the captured values. Git history keeps the old file.

### D1274. The FX pool runs ranges of 8 frames and up

- **Status:** accepted.
- **Decided by:** owner asked to change the threshold only if the data support it (2026-12-23); the value is from the measurement below.
- **Context:** Both fork/joins of a range (layers, racks) stayed on the audio thread under 32 frames ([D1201](D1201-the-layers-of-a-block-are-generated-in-parallel.md)), so a low latency buffer got nothing from the workers.
- **Decision:** `MIN_PARALLEL_FRAMES` is 8. This replaces the 32 frame threshold of D1201; the rest of D1201 stands.
- **Why:** 3 workers, paced, 4 vCPU Linux guest, late blocks of `worst`: 44 % to 2.5 % at 8 frames, 39 % to 1.3 % at 16, 55 % to 0.9 % at 24 ([fx-worker-pool](../research/fx-worker-pool.md) section 7). `typical` gains at 16 and 24. At 8 its mean grows from 0.067 to 0.079 ms of 0.167 ms, with the same late blocks. Output is bit identical.
- **Alternatives:** 16 (no measured cell gets worse, but 8 frame buffers keep missing 44 % of `worst`); a threshold by the work in the range (needs a cost estimate, for a 12 us difference in one case); one fork/join for both stages (not measured, the two wake-ups already pay off).
- **Impact:** Workers wake up to four times as often per second on 8 frame buffers. `engine/block.rs`, `engine/generate/`, [fx-worker-pool spec](../specs/fx-worker-pool.md). Windows is on by default and is not measured.

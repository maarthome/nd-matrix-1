# LLE as a live backend: speed and allocations

- **Checked:** 2026-12-26
- **Sources:** OS v1.66 update (public download, `tools/nord_os_urls.py`), unpacked with `ns4 inspect --unpack`, `tools/ns4_dsp_images.py`, `ns4_dsp_ldr.py` (FX, PNO, ORG) and `ns4_dsp_raw.py` (SY, SMP); `lle_engine_run`; a temporary counting-allocator harness over `LleEngine::process_block` (not committed). One shared 4 vCPU cloud container, one run each, so orders of magnitude only.
- **Question:** can the LLE run inside an audio callback, and if not, what does a live backend need?

## 1. Speed (virtual time against wall time)

All eight chips loaded, one key, no stored program (the output is silent; the work is the same order).

| Run | Times slower than real time |
|---|---|
| `lle_engine_run --fx-routing firmware --ticks 4800` (interp, baseline ARM, 1 thread) | 45.8 |
| the same with the default routing | 47.6 |
| `--sharc-tier uop --arm-tier sb --dsp-threads 4 --ticks 24000 --warmup 4800` | 31.6 |
| `process_block`, 5,120 frames at 48 kHz, interp (idle, key, held) | 65, 61, 50 |
| plugin live engine (`live_engine::tests`, superblock ARM, uop, 1 thread, 1,024 frames) | 28.3 |

The DSP passes are over 90 % of the wall time.

## 2. Allocations inside `process_block`

| ARM side | Allocator calls |
|---|---|
| `FakeArm`, mailbox and sample chips (`tests/engine_no_alloc.rs`) | 0 |
| real `Arm0`, all chips, 5,120 frames | about 5,100 (41.9 MB), idle and with a key alike |

The stack of the first calls is `Machine::run_cached` -> `decode_page` -> `cpu/predecode::build_page`: `nord-arm` allocates an 8 KiB predecode page again during the timer interrupt. Only the first calls were traced.

## Implications

- The LLE cannot run in an audio callback. It needs a worker thread, a ring to the callback and silence on underrun.
- Even on a worker thread it produces a small fraction of the frames a host consumes, so live play is not usable on this class of machine.
- `process_block` is allocation free only over the tested doubles. With `Arm0` it is not, until `nord-arm` reuses its predecode pages.

## Follow-ups

- Reuse predecode pages in `nord-arm` (bean `ns4-lle5`, package W12).
- The worker-thread backend is in the plugin behind the cargo feature `lle` ([lle-io](../specs/lle-io.md)).
- 2026-12-27: the backend fills the program store from the user's `.ns4b` ([lle-io](../specs/lle-io.md), live program store). The speed table above was not repeated with a stored program; one run of `live_engine::tests` on a loaded container gave 61x.
- Repeat the speed table on a desktop host with a stored program.

---
# ns4-qll9
title: PNO core 1 full pass harness (sharc-pass) and organ end to end
status: completed
type: task
created_at: 2026-11-13T14:36:30Z
updated_at: 2026-12-26T17:00:00Z
---

Context: the oracle ran single PNO routines only. Higher Goal: run real organ programs end to end through the P4I pass. Acceptance Criteria: - [x] sharc-pass runs the complete pass with ARM scripts - [x] Pipe and Vox chord audio - [x] writer of the 0x1229B3 weights located - [x] key flag writer. Out of Scope: nord-core, sharc core. Summary of Changes: see PR.

2026-12-26 sweep: left: the ARM key flag writer (and taper writer) is still not located, [OQ17](../docs/OPEN-QUESTIONS.md). The other three boxes hold ([pno-full-pass](../docs/research/pno-full-pass.md)).

2026-12-26: the writer is the Vox key handler `0xC0225D78` (`0xC0225E2C` flag, `0xC0225E4C` / `0xC0225E50` row words; release `0xC0225AC8`). The "taper words" are a per-row key count and gain sum ([pno-full-pass](../../docs/research/pno-full-pass.md) s8, `tools/arm_vox_flags.py`). Follow-up for the organ owner: native `vox_timeline` doubles the level of two keys folded onto one row and slot.

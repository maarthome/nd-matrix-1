---
# ns4-lla6
title: 'ARM to DSP message delivery time and order'
status: completed
type: task
priority: normal
created_at: 2026-11-28T19:41:19Z
updated_at: 2026-12-26T19:00:00Z
parent: ns4-lle1
---

## Context
Audit rows A06 of [`docs/research/lle-assumptions-audit.md`](../../docs/research/lle-assumptions-audit.md).

The engine applies a message before the target node's next pass, in ARM order, with no SPI frame, DMA or P4I latency; FX nodes see it up to two ticks later (`docs/specs/lle-engine.md` "Who owns time"). `docs/research/org-system-run.md` s5 lists the link as not modelled, `crates/nord-sharc/src/runner/msg.rs:7` maps word 2 to `base + word 1` by effect, and the ARM flow-control routine (`0xC006CA48` in OS v1.66) is stubbed to return 1. The link is microseconds against a 46.08 us pass, but it decides in which pass a gain or key word lands.

## Higher Goal
No `ASSUMED` tag is left on a constant the LLE output depends on where firmware, a public datasheet, a local recording or a hardware measurement can settle it, so the LLE output matches the real keyboard (epic `ns4-lle1`, audit [`docs/research/lle-assumptions-audit.md`](../../docs/research/lle-assumptions-audit.md)).

## Acceptance Criteria
- [x] ARM SPI clock and frame format are read from the firmware's SPI registers (the module clock depends on `ns4-lla1` / `ns4-lla5`) and the frame time is computed
- [x] The DSP receive ISR length in SHARC cycles for a 3-word message is measured on the core model; the window from the last SPI word to the DM store is stated
- [x] The flow-control condition is read from the disassembly and the number of calls in a program load that would block is counted
- [x] The engine keeps "before the next pass" with the window documented, or gets a latency model (decision recorded)
- [ ] Optional: logic analyzer capture of one key-down message group against the DAC word clock
- [x] `msg.rs:7` and the spec lines are retagged
- [x] Every tag touched is changed in the doc comment next to the item and mirrored in its spec in the same PR (`.agents/rules/provenance-in-code.md`); what stays unresolved moves to `docs/OPEN-QUESTIONS.md`
- [x] The row is removed from the audit note, or its target tag is recorded there

## Out of Scope
Modelling SPI2 and the DSP DMA in the engine unless the numbers call for it.

2026-12-26 sweep: left: all criteria. Audit row A06 is unchanged in [lle-assumptions-audit](../../docs/research/lle-assumptions-audit.md); no SPI timing or ISR measurement is recorded.

2026-12-26 ([arm-dsp-wire](../../docs/research/arm-dsp-wire.md), PR #1673): SPI1 `SPIFMT2 = 0x00160710` (run), 28.5 MHz, 3 words 3.37 us; the parameter writes use EMIFA CS3, not SPI. No DSP receive ISR: link port DMA, 0 instructions (`lle_link_checks` on FX, PNO, ORG). Flow control is on SY and SMP writes and SPI reads only; start-up load: 1,516 SMP sends, window full 76 to 464 calls. Keep "before the next pass" (D1673). Audit row A06 keeps its result and target tag. Left: the optional logic analyzer capture (needs hardware); the latency is OQ102.

2026-12-26 closed: every required criterion is met (PR #1673, [arm-dsp-wire](../../docs/research/arm-dsp-wire.md), D1673; `runner/msg.rs` retagged). The one unticked box is optional and needs hardware; the latency stays open as OQ102 in [OPEN-QUESTIONS](../../docs/OPEN-QUESTIONS.md).

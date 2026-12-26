---
# ns4-sq7e
title: 'Sample voice: port the per-voice peaking EQ of the sty tables'
status: todo
type: task
priority: low
created_at: 2026-12-26T19:00:00Z
updated_at: 2026-12-26T23:30:00Z
parent: ns4-trkb
---

**Context**: PNO core 2 runs one peaking EQ band per sample voice ([fx-swept-bank-eq](../docs/research/fx-swept-bank-eq.md), D1711a). The engine does not model it.

**Higher Goal**: sample playback matches the firmware.

**Acceptance Criteria**
- [ ] Trace the enable bit (`DM(8, I4)` bit 3) and the dry gain (`DM(9, I4)`)
- [ ] Join `\0sty` bytes to the ARM object fields by running the parser
- [ ] Port the band into the sample voice, tested against `tools/sample_eq_lle.py`

**Out of Scope**: Amp EQ, FX chain.

2026-12-26 sweep 2 (`main` @ `9cdbb32f`): **Actionable now.** Trace DM(8,I4) bit 3 and DM(9,I4) with the LLE on a factory sample, then join the \0sty bytes by running the ARM parser. Full remainder: All three boxes: trace enable bit and dry gain, join the sty bytes to ARM fields, port the band.

---
# ns4-axzd
title: Hardware vs emulation comparison workflow (fast and LLE vs clip)
status: in-progress
type: task
created_at: 2026-11-28T23:07:53Z
updated_at: 2026-12-26T23:30:00Z
parent: ns4-trkb
---

## Context
The fast engines should match the exact LLE render and the real keyboard. audio_compare (ns4-a7cq) scores two renders; nothing ran a hardware clip through both engines.

## Higher Goal
One documented command gives each fast-engine change a distance to the hardware clip and to the exact render.

## Acceptance Criteria
- [x] Inventory of local real-hardware audio
- [x] tools/hw_compare.py (+ core, tests): clip, fast render, LLE render, resample, score
- [x] docs/research/hardware-comparison.md: procedure, lossy-clip metrics, results, controlled recording spec
- [x] Run on 4 segments (piano, organ, synth lead, pad)
- [ ] LLE rows scored (blocked: LLE renders silence, ARM key-flag writer missing)

## Out of Scope
Making the LLE engine audible; golden digest tests (cloud session); any engine or constant change.

## Summary of Changes
See the PR.

## 2026-12-23
The block reason in the last box is stale: the LLE engine now renders non-silent audio ([lle-fx-routing](../docs/research/lle-fx-routing.md) s3). No LLE row has been scored since; `tools/hw_compare.py` still needs to be re-run with a program EEPROM (and `--sample` / `--library` where the program uses them).

2026-12-26 sweep: left: score the LLE rows against the hardware clips; [hardware-comparison](../docs/research/hardware-comparison.md) still records them as silent.

2026-12-26: re-run with boot log, volume, library and sample flags: `lead_note` LLE is scored (6.31 dB shape, fast 6.97); piano, pad and Farfisa renders are still silent, so the box stays open ([pc-bean-items](../docs/research/pc-bean-items.md) s7).

2026-12-26 sweep 2 (`main` @ `9cdbb32f`): **Actionable now.** Find why the piano, pad and Farfisa programs of hw_compare_segments.json render silence in the LLE (include the 3.4e38 peak into pno2) and let hw_compare.py pass boot, library and sample flags. Full remainder: Piano, pad and Farfisa LLE renders are silent; only lead_note is scored, and scoring needs the local clips.

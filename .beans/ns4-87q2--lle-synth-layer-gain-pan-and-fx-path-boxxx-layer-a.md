---
# ns4-87q2
title: LLE synth layer gain, pan and FX path (Boxxx layer A)
status: in-progress
type: task
priority: normal
tags:
    - lle
    - synth
created_at: 2026-12-20T18:03:09Z
updated_at: 2026-12-24T19:00:00Z
---

## Context
D341 made the Boxxx synth voice peak in the LLE, but the level and spectrum were not comparable with the oracle and the hardware because of an assumed missing layer gain, pan and FX send.

## Higher Goal
LLE parity of the synth layers with the native core and the hardware, so the LLE can serve as oracle for Boxxx (A:28).

## Acceptance Criteria
- [x] Find where layer gain, pan and FX send are applied and what the harness lacks (research note, addresses, reproduce commands)
- [x] Implement what is missing behind opt-in flags with tests (unrouted-write dump, `tools/lle_layer_probe.py`; no gain or pan stand-in needed)
- [x] Compare layer A level and spectrum LLE vs native vs hardware clip with a reproducible command, report what matches and what does not
- [x] Tag constants, update spec, ROADMAP, decision D343 (renumber on merge)
- [x] Program cutoff and envelope words: boot log captured on a blank EEPROM hid them; `arm_bulk_tables.py capture --eeprom` fixes it (layer A peak 40 Hz)
- [x] Level parity with layers B, C, arp and piano in the LLE run: measured, parity not reached (layer C is 4 dB off against A; the piano runs apart and is summed), [lle-layer-level-parity](../docs/research/lle-layer-level-parity.md)
- [ ] Piano in the same LLE run as the synth layers: the SMP transmit ring stays 0 on the firmware routing (with `ns4-fsp1`)

## Out of Scope
Native core changes, default render changes, a cutoff or envelope word stand-in.

## Summary of Changes
Layer gain VERIFIED as firmware FX1; no layer pan in the program record; the program cutoff and envelope words were absent from a blank-EEPROM boot log (capture with `--eeprom`: layer A peak 40 Hz). `--dump-msgs` writes `unrouted-CHIP-coreK.msgs`; `tools/lle_layer_probe.py`; docs/research/lle-synth-layer-gain-path.md.

2026-12-24: `lle_layer_solo` and `tools/lle_layer_parity.py` measure Boxxx layer by layer. Synth A, B, C and their arpeggiators run together on the firmware routing (the solo runs add up within 0.4 dB); the piano needs the assumed routing and bus tap.

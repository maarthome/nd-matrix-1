---
# ns4-g18t
title: 'Trace the 18 census gaps of unknown cause to a firmware path'
status: in-progress
type: task
priority: high
created_at: 2026-12-27T06:00:00Z
updated_at: 2026-12-27T07:00:00Z
parent: ns4-tg1t
---

**Context**: the census of 2026-12-27 left 18 large gaps with no switch that closes them ([audio-remaining](../docs/research/audio-remaining.md) s5.4).

**Higher Goal**: every large gap has a named side (source, effects, routing, LLE) and a proof.

**Acceptance Criteria**
- [x] The 18 re-scored on current `main` with fresh LLE renders
- [ ] Each remaining gap: side and proof, fix ported when the firmware settles it, else the blocker recorded here

**Out of Scope**: flipping a default without the D22 numbers; tuning a constant.

## Re-score on `main` at `987ad01f9` (new LLE defaults, level offset of the 2026-12-27 run)

| Closed (score under 3) | Score before to now |
|---|---|
| Dramatic Opening (D) | 9.3 to 1.1 |
| EP Steps (F) | 4.1 to 0.6 |
| Steam Piano (E) | 3.5 to 1.0 |
| Rose Synth Piano (D) | 3.1 to 1.3 |
| Boxxx (A) | 4.8 to 1.7 |
| Gray Pad Whl (C) | 3.7 to 2.5 |
| PWM Pan Pad (B) | 3.1 to 2.9 |

These closed with defaults merged after the census (D1595 among them); the single cause of each was not isolated.

| Open | Score now | Side | State |
|---|---:|---|---|
| Unclocked Pad (F) | 6.0 | source (dry +18.7 dB) | sample layer B suspected: the level stays with the filter change |
| Silent Upright (F) | 5.1 | source, band pass rate | traced and ported opt-in ([synth-filter-2f](../docs/research/synth-filter-2f.md)); mid band and default open (no D22 clips) |
| TapePiano AT (C) | 4.3 | source (dry -17.9 dB) | not traced |
| PineScape Synth (E) | 3.8 | source (dry colour 15.5) | not traced |
| Favorite Video (B) | 3.6 | source (dry colour 17.8) | not traced |
| Helium Whl (E) | 3.6 | source (dry +8.2 dB) | not traced |
| Amped Phase Clav (D) | 3.5 | effects (dry matches, tail +35 dB) | not traced |
| Clean Marimba AT (F) | 3.4 | effects (dry matches) | not traced |
| Wah EP Ondre J (E) | 3.0 | effects | not traced |
| Solo n Walk B3 (B) | 3.0 | source (organ, dry colour 12.8) | not traced |
| Bubbles Mk I (A) | 3.0 | effects (dry matches) | not traced |

The "Side" of the open rows other than `Silent Upright` rests only on the effects-off render; it is not yet a proof of a mechanism.

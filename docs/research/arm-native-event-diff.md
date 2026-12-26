# ARM vs native DSP event diff

Checked: 2026-12-26

Sources:
- ARM events: `docs/research/data/arm-dsp-events.json` (derived DSP events of the firmware).
- Native events: `native-dsp-events.json` (`native_event_trace` bin of `nord-tools`).
- Diff: `tools/arm_native_event_diff.py`; ranked rows in `docs/research/data/arm-native-event-diff.csv`.

Question: which factory programs make the firmware send different note / gate events than the native engine for the same keys (60, 64, 67, velocity 100, held 1.0 s, released at 0.7 s, 120 BPM)?

Programs compared: 384 (ARM programs without a native run: 0).

## Classes by programs affected

| Rank | Class | Programs | Layers | Tag |
|---|---|---|---|---|
| 1 | `arp_start` | 20 | 22 | EMPIRICAL (the harness restarts the clock at the key, ASSUMED phase) |
| 2 | `arp_key_step` | 4 | 4 | VERIFIED (note bytes); the one-key pool is a harness input |
| 3 | `key_off` | 2 | 2 | EMPIRICAL (25 ms tolerance ASSUMED) |
| 4 | `note_set` | 1 | 1 | VERIFIED (note bytes) |
| 5 | `voice_retrigger` | 1 | 1 | VERIFIED (event counts) |
| 6 | `step_period` | 1 | 1 | EMPIRICAL (5 % tolerance ASSUMED) |
| 7 | `note_length` | 1 | 1 | EMPIRICAL (25 ms tolerance ASSUMED) |
| 8 | `velocity` | 0 | 0 | VERIFIED (velocity byte at 100) |
| 9 | `arp_notes` | 0 | 0 | VERIFIED (note bytes); one step of index shift allowed |
| 10 | `gate_duty` | 0 | 0 | EMPIRICAL (0.10 tolerance ASSUMED) |
| 11 | `dsp_word_missing` | 0 | 0 | VERIFIED (word list) |

## Largest mismatch per class

| Class | Program | Layer | ARM | Native | Detail |
|---|---|---|---|---|---|
| `arp_start` | Bank A/Boxxx | B | 0.0 | none | one side |
| `arp_key_step` | Bank E/24 Frames J3 | A | [84] | [60, 64, 67] | step at the key press |
| `key_off` | Bank E/Americana II | B | 700 | None | note-off on one side only |
| `note_set` | Bank E/Americana II | B | [48] | [48, 52, 55] | note-on pitches |
| `voice_retrigger` | Bank E/Americana II | B | 1 | 2 | note-on bursts |
| `step_period` | Bank F/Moving Chords | A | 370.0 | 277.8 | arp step period ms |
| `note_length` | Bank C/Gravity Pattern | A | 165.0 | 137.4 | median note ms |

## Implications

- Classes at the top affect the most programs; fix them first, one PR per class.
- Tolerances are tooling choices (`ASSUMED`); counts are exact.
- Rows come from derived events only, so a class can hide another cause (for example a `note_set` hit from a key split).

## Follow-ups

- Causes and open items: [arm-native-event-diff-causes](arm-native-event-diff-causes.md).
- Add a native counterpart per `dsp_word_missing` word, or document why none is needed.

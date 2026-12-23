# The filter envelope has no 0.5 floor on the full machine

- **Checked:** 2026-12-23, OS v1.66.
- **Sources (local, never committed):** `lle_engine_run --probe pno2:0xC2925` (the cutoff coefficient `R`), one LP24 program (cutoff knob 59, Filter Env Amt 0.65, filter velocity on, key 56, velocity 100), and a copy with only the filter decay knob changed.
- **Question:** the ORG core 2 oracle stops every decay record at 0.5 ([synth-env-law](synth-env-law.md)). Does the filter envelope of a played note stop there?

## Findings

Envelope = semitones of `R` above its end value, over the value at the key (68).

| Time after the key | 0 | 21 ms | 42 ms | 104 ms | 188 ms | 250 ms | 500 ms | 1 s |
|---|---|---|---|---|---|---|---|---|
| Decay knob 37 (188 ms shown) | 1.00 | 0.56 | 0.33 | 0.066 | 0.002 | | | |
| Decay knob 60 | 1.00 | | | 0.57 | | 0.29 | 0.089 | 0.009 |

- **No floor (VERIFIED, run):** `R` returns to the base cutoff on both settings. A 0.5 floor would hold it 34 semitones higher.
- **Time (VERIFIED, run):** knob 37 is an exponential near -26 / s, 40 dB down in about 180 ms. The settled rate table gives 188 ms for that knob (test `filter_envelope_is_40_db_down_at_the_displayed_decay_time`). The default (stale) table gives 120 ms.
- `--synth-fw-adr-law` held the filter at the floor, so its filter never closed. It now takes the oracle attack only.

## Implications

- `--synth-fw-adr-law` and `--synth-settled-rates` now have the same decay records.
- The sweep in [synth-adr-sustain-consumer](synth-adr-sustain-consumer.md) named the filter floor as the open cause of the `Wooden Queen` and `Daft Lead` jumps.

## Follow-ups

- Why the ORG oracle keeps 0.5: its records are the image default, and the full machine writes `DM(0xC0DCE)` while running. Which record a voice's filter chain reads is not traced.
- Factory sweep and hardware comparison not re-run.

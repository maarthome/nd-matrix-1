# The Unison stereo ratio on the full machine is tan(pi/8)

- **Checked:** 2026-12-27, OS v1.66, release build.
- **Sources (local, never committed):** OS v1.66 update images and factory programs; `lle_engine_run` (firmware routing, every effect off, one held note, 40,000 ticks). Committed numbers: [synth-unison-pan-lle.csv](data/synth-unison-pan-lle.csv).
- **Question:** the engine pans a Unison voice with 0.43 in its weaker channel, fitted from a video ([synth-unison-level](synth-unison-level.md)). The ARM writes the lane weights 0.92388 / 0.38268, a ratio of 0.41421 ([synth-unison-loudness](synth-unison-loudness.md)). What comes out of the machine?

## Method

`tools/synth_unison_pan_lle.py` edits `Smooth Lead` to one synth layer with the wanted oscillator, Unison 1 and everything else that moves the sound off. It picks the two voices (+-2 cents) out of each output channel at a few harmonics and divides the weaker channel by the stronger.

```bash
python tools/synth_unison_pan_lle.py --runner target/release/lle_engine_run \
    --ns4 target/release/ns4 --lle-dir LLE_DIR --template "FACTORY/Program/Bank A/Smooth Lead.ns4p" \
    --work target/unison_pan --out docs/research/data/synth-unison-pan-lle.csv
cargo test -p nord-core --lib the_unison_pan_equals_the_full_machine_reading
```

## Results

| Oscillator | Weaker over stronger channel | Tag |
|---|---|---|
| PURE sine, triangle, saw, square | 0.4142 to 0.4150 | VERIFIED (run) |
| Categories 1 and 2, SHAPE triangle and pulse, sub | 0.4142 to 0.4151 | VERIFIED (run) |
| Wave (category 0, wave 0), harmonic 2 | 0.4143 | VERIFIED (run) |
| Wave, harmonics 1 and 3 | 0.459 to 0.765 | not read: other content shares those bins |
| SUPER (category 5), MULTI (category 6) | 1.000 (equal channels) | EMPIRICAL (one patch each) |

The voice 2 cents below the pitch is on the right and the one above on the left, as in the engine.

## Limits

- Unison 1 only; settings 2 and 3 use the same lane weights (ARM words) and were not rendered.
- One wave of the wavetable bank, one key per oscillator.
- Not compared with hardware beyond the earlier video reading of 0.43 to 0.45.

## Implications

- The Analog (except SUPER and MULTI) and Wavetable unison with the firmware weights now use `tan(pi/8)`.
- SUPER and MULTI: the engine pans their partner voices and the machine does not. That is a different behaviour, not a ratio, and is left as it is.

## Follow-ups

- Trace what Unison does on SUPER and MULTI (their lane weights change with the setting).
- Samples: no firmware pan is known for the default sample unison.

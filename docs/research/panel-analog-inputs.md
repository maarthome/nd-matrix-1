# Analog inputs of the host firmware: mod wheel, pedals, aftertouch, Master Level

- **Checked date:** 2026-12-23.
- **Sources (local, never committed):** OS v1.66 `bank0_CODE.bin`, `bank0_SRAM.bin` and `bank1_CODE.bin` (service image), run in `nord-arm` / `unicorn`; factory bank `Nord Stage 4 Factory Restore RevK v1.66.ns4b`. Derived facts only.
- **Question:** how are the panel wheel and the pedal jacks read and by what law (`audio-remaining.md` row 22); is Master Level read by a converter and applied digitally, with which taper?

## 1. Result

| Input | Path | Law | Tag |
|---|---|---|---|
| Master Level | converter, digital | DSP word `DM(0xB6518)` (FX core 1) = `(v / 127)^2`, `v = raw >> 1` | `VERIFIED` (run) |
| Mod wheel | converter, digital | `v = raw >> 1`; a change of 1 step is ignored (except to 0) | `VERIFIED` |
| Aftertouch | converter, two sensors | `min(127, max(table_a[raw_a >> 1], table_b[raw_b >> 1]))` | `VERIFIED` (function); the tables are calibration |
| Expression / control / swell pedal | converter, function of the detected pedal | s4 | `VERIFIED` (function); not reached end to end |
| Pitch stick | converter | calibration table, then an adaptive one-pole smoother | disassembly only, `ASSUMED` |
| Sustain and switch pedals | converter records | not decoded | open |

The pots are not in the audio path as far as the firmware shows: the Master Level position arrives as a number and leaves as a DSP gain word. Whether an analog stage exists after the DAC cannot be shown by firmware.

This corrects [firmware-gesture-timings](firmware-gesture-timings.md) s5 ("there is no ADC"): the samples arrive in SRAM without any register access of the ARM code that was watched, and the harness stubs never wrote them.

## 2. Where the samples come from (`VERIFIED`, run)

- Every 8 ticks the SRAM routine `0x800011A8` asks a reader object (`0xC005B3B8`) for 40 bytes at `0x8000C160` (10 main board records of 4 bytes); a second routine compares the panel records at `0x8000C060 + n`.
- The reader takes each destination from one byte of a 64 byte buffer at `0x8000F800` (`group * 8 + channel`), after a data cache invalidate, so something outside the ARM core fills it. Which peripheral does is not traced (`ASSUMED` a converter behind DMA).
- Panel pots: logical inputs 0 to 42 are groups 1 to 7 with 6, 8, 2, 6, 6, 7 and 8 channels. Input 0 is Master Level (s5). The service image lists 43 panel controls (Master Level, Rotary Drive, the layer levels, the nine drawbars, ..., Reverb Amount), which matches the count; only Master Level was identified by its effect.
- Main board (10 records): wheel at group 1 channel 7, aftertouch at group 0 channels 6 and 7, the pedal inputs in group 0.

## 3. Mod wheel and MIDI CC1 are the same path (`VERIFIED`)

With factory programs E:45 `Vibra-Spin Whl` and C:42 `EP Chop Whl` in the program store, the panel wheel at raw 254 and MIDI `CC1 = 127` send identical DSP words (15 and 23 words). `tests/panel_analog_fw.rs::the_panel_wheel_sends_what_midi_cc1_sends`. So the morph law of [morph-census](morph-census.md), measured through MIDI, holds for the panel wheel.

## 4. Conversion laws

Check: `uv run --with unicorn python tools/arm_analog_laws.py check target/fw_unpacked/bank0_CODE.bin target/fw_unpacked/bank0_SRAM.bin` calls each firmware function on synthetic inputs (wheel 256, expression 16,384, aftertouch 5,408, over tables below 127 and a clipping pair: no difference from the model).

Expression pedal (`0xC0071BE8`), `x = raw * (gain + 64)`:

| Detected kind | Value |
|---|---|
| 0, 1, 2 | `min(127, x >> 7)`; 127 when `x >= 0x3FC0` |
| 3, sub 0 | `(255 - clamp(level * 272 / ref, 0, 255)) >> 1` |
| 3, sub 1 | `min(127, (level * 255 / ref) >> 1)` |

`level = 255` when `x >= 0x3FC0`, else `x >> 6`. `gain` is the pedal gain setting, `ref` a measured full-scale sample. Which menu entry gives which kind is not traced.

## 5. Master Level

- The word is exactly `(v / 127)^2` for every value sent in a full sweep up and down (error 0). On a slow sweep `v` trails `raw >> 1` by one step (the 1 step dead band of s1).
- Over MIDI the same word is written by the volume event ([piano-receiver-scale](piano-receiver-scale.md) s5, sender A). The 128 entry taper of that note (sender B) belongs to the programmable `Fnc_Volume` function, not to this pot: the pot sends the square alone.
- **What the port does today:** the standalone app and the plugin multiply the output by the slider value (linear, `audio/callback.rs`; plugin `master_level`). At half travel that is -6.0 dB against -11.9 dB on the firmware. No default change here (D22: owner's decision).

## 6. Physical calibration against laws

| Calibration of a sensor (cannot come from the image) | Law in the firmware |
|---|---|
| Mechanical travel to raw sample, for every input | `>> 1`, dead band |
| Aftertouch tables, pitch stick table and rest position | maximum of the two sensors; smoothing |
| Pedal reference sample and detected type | the formulas of s4 |

## Implications

- `audio-remaining.md` row 22: the panel wheel is now observed and equals CC1. The pedal jack stays unobserved end to end.
- The LLE engine can take knobs and the wheel as `PanelEvent::Analog` ([lle-io](../specs/lle-io.md)).

## Follow-ups

- Simulate a connected pedal (detection state machine `0xC0071CA4`) and run the jack end to end; decode the sustain and switch inputs.
- Name the other 42 pot inputs by their effect.
- Owner: whether the port's Master Level becomes `(v / 127)^2`.

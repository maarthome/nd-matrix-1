# The LLE golden run dropped a held sustain pedal: the firmware's startup read of the pedal jack

- **Checked:** 2026-12-26, OS v1.66, release build.
- **Sources (local, never committed):** OS v1.66 images, the factory program `Smooth Lead` as the stored program (`tools/make_program_eeprom.py`), its boot stream (`tools/arm_bulk_tables.py capture --eeprom`), `lle_golden`, `lle_engine_run`.
- **Question:** why does a golden run release a note that the pedal holds, near tick 20,190, and why does the synth tap never release ([synth-sustped](synth-sustped.md) s6)?

Tags follow `.agents/rules/provenance-in-code.md`.

## 1. The dropped pedal

The ARM keeps one hold level per pedal in its key manager (`0xC00C73EC`). MIDI CC 64 sets it. So does the reading of the sustain pedal jack. The LLE has no converter, so the jack samples (group 0 of the buffer at `0x8000F800`, [panel-analog-inputs](panel-analog-inputs.md) s2) stay 0.

| Case (no key, no MIDI pedal) | Calls of `0xC00C73EC` after `Arm0::boot`, tick and level | Status |
|---|---|---|
| Buffer as the harness leaves it (all 0) | tick 18,924: 1; tick 20,184: **0** | VERIFIED (run, temporary probe) |
| Group 0 channels 0 to 5 set to `0x80` | tick 18,924: 2; tick 20,184: 0 | VERIFIED (run) |
| Group 0 channels 0 to 5 set to `0xFF` | tick 20,184: **4** (the level MIDI 127 gives) | VERIFIED (run) |
| No further call up to tick 30,000 | | VERIFIED (`crates/nord-lle/tests/pedal_jack_fw.rs`, `NS4_LLE_DIR`) |

So the firmware reads the jack once, about 0.84 s after the boot reaches its main loop, and that reading replaces whatever MIDI had set. A pedal pressed before tick 20,184 was cleared there; one pressed after it held. On the keyboard the read is over before anyone can play. Which of the six channels is the sustain jack was not narrowed, and neither was what the tick 18,924 call is for.

**Fix:** a run that scripts a sustain or sostenuto pedal (CC 64, CC 66) first runs the booted ARM for 20,200 ticks (`nord_lle::pedal_settle`). These ticks are before engine tick 0, so scripts keep their tick numbers. Runs without such a pedal are unchanged, so no pin or digest of theirs moves. `lle_golden` (`--sustain`, `NS4_LLE_CC`) and `lle_engine_run` (`--cc`) both do it.

| `NS4_LLE_KEYS` key 60, pedal 127 at tick 14,000, lift at 36,000 | Key-off word on PNO core 2 | Status |
|---|---|---|
| Key-up at 16,000, before the fix | tick 20,184 | VERIFIED (run) |
| Key-up at 16,000, after | tick 36,000 (the lift) | VERIFIED (run) |
| Key-up at 30,000, no pedal | tick 30,000 | VERIFIED (run) |

## 2. The synth tap never releases

This is a second, separate thing. The tap (`NS4_LLE_SYNTH_TAP`, `--synth-tap`) reads the voice stage records of PNO core 2, ahead of the amp envelope.

| Same program and keys (note off at tick 9,500, 42,000 ticks) | Host level, 100 ms windows | Status |
|---|---|---|
| Synth tap (note off at tick 16,000) | flat at about -34 dB after key-off | EMPIRICAL |
| `NS4_LLE_FW_ROUTING=1` | -39 dB held, falls to -92 dB | EMPIRICAL |

The tap's reading point as the reason is **ASSUMED** from that contrast; the DSP code between the stage records and the amp was not traced. Nothing changed in the tap.

## Implications

- Gate, release and pedal checks on the LLE must use the firmware routing (`NS4_LLE_FW_ROUTING=1`, `lle_engine_run --fx-routing firmware`), not the tap.
- The rows of [synth-sustped](synth-sustped.md) s6 that avoided tick 20,190 stand.

## Follow-ups

- The sustain and switch pedal jacks are still not decoded ([panel-analog-inputs](panel-analog-inputs.md) s1).
- OS v1.68: the tick was not measured.

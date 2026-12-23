# Delay on the FX bus: the dry note with a feedback effect, and the bus scale

- **Checked date:** 2026-12-23
- **Sources (local, never committed):** OS v1.66 ARM and DSP images; ARM boot captures of the factory programs `Sidechain Whl II` (`CHOR` on the delay), `B3 Jazz Split` (`SPACE`) and `B3 Old Forest` (`tools/arm_bulk_tables.py capture --eeprom`); `lle_golden` scenario `pno-key` with `NS4_LLE_BOOT_POOLS=1` (D312); `tools/lle_fx_bus.py`. Numbers and addresses only.
- **Question:** the delay-feedback ports and `delay_line` rest on two ASSUMED points: that the hardware colours the dry note, and that the engine's sample scale is the FX bus scale. What can the firmware say about each?

## 1. The dry note: the ARM links the effect after the delay, on the same buffer

`lle_fx_bus.py links`. The earlier notes installed the two records in the harness rig; here the ARM itself links them from the recalled program.

| Program | Delay record | Next record | Input buffer of both |
|---|---|---|---|
| `Sidechain Whl II` | `0x1208AF` (synth), `0x1206B0` (piano) | `0x123798` (`CHOR`, [fx-delay-chorus](fx-delay-chorus.md)) | the same (`0xC0460`, `0xC0470`, `0xC0478`) |
| `B3 Jazz Split` | `0x1208AF`, `0x1206B0` | `0x123C0F` (synth), `0x123ABE` (piano) (`SPACE`, [fx-delay-space](fx-delay-space.md)) | the same (`0xC0458`, `0xC0460`, `0xC0470`) |

The delay rewrites its buffer with dry plus repeats, so the second record processes the dry note. **VERIFIED** (LLE, ARM-linked, `CHOR` and `SPACE`). `VIBE`, `FLAM` and `ENS` were wired in the harness only ([fx-delay-vibe](fx-delay-vibe.md), [fx-delay-flam](fx-delay-flam.md), [fx-delay-ens](fx-delay-ens.md)). No hardware recording.

## 2. The bus scale

| Measurement | Value | Tag |
|---|---|---|
| Host peak over the peak of the loudest FX1 bus buffer (`B3 Old Forest`, 6,000 ticks, `lle_fx_bus.py gain`) | 0.1865 (0.007757 / 0.04160): the master word `0x3E3F1412` = 0.1866 and nothing else | VERIFIED (LLE, one program; the trace samples the last block of each tick) |
| Bus over engine sample, if the engine's scale is the DAC fraction (`DAC = 2 * host`, [absolute-level-chain](absolute-level-chain.md)) | `1 / (2 * 0.1866)` = 2.68 | ASSUMED (the premise) |
| Bus over engine from the levels of the same program and note (`ns4 render-patch`, peak 0.308, against the bus peak) | 0.135 | EMPIRICAL (one program; the effect paths differ) |

The two do not agree: the native render of this program is 26 dB above the LLE output. **The absolute scale stays open**; it belongs to the level chain work (row 25 of [audio-remaining](audio-remaining.md), bean `ns4-lvc1`).

## 3. How much the scale matters to the delay

`cargo test -p nord-core --lib tests_delay_bus_scale -- --nocapture`: the engine delay (`delay_line`, filter, feedback 0.8, 20 ms) run with its samples scaled to each candidate and back; level of the difference after the burst.

| Burst level | Bus / engine | Digital | Analog (`delay_analog_fw`) |
|---|---|---|---|
| 0.05 | 2.68 | -54.1 dB | -45.9 dB |
| 0.3 | 2.68 | -74.4 dB | -31.2 dB |
| 0.05 | 0.135 | -21.2 dB | -20.4 dB |
| 0.3 | 0.135 | -46.5 dB | -36.3 dB |

Only the level stage's floor and cap and the Analog shaper see the absolute level; the `CHOR` and `SPACE` routines are linear stages on the delay output (ASSUMED for the chorus's modulation path).

## Implications

- Neither point is a reason to hold `--fx-delay-feedback-chorus` or `--fx-delay-feedback-space` back against the firmware: the wiring is the ARM's, and the scale does not enter them.
- `delay_line` and `delay_analog_fw` depend on the scale only for quiet tails (Digital) and drive (Analog), by the table above.

## Follow-ups

1. The absolute scale (level chain).
2. A hardware recording of one short note with a feedback effect.
3. The same ARM-linked check for `VIBE`, `FLAM`, `ENS`.

## Reproduce

```bash
cargo build --release -p nord-tools --bin lle_golden
cargo build --release -p nord-core --bin ns4
# one EEPROM and boot capture per program
uv run --with unicorn --with capstone python tools/lle_pump_clock.py patch --eeprom BASE.eeprom \
    --program P.ns4p --value 0 --out P.eeprom
uv run --with unicorn --with capstone python tools/arm_bulk_tables.py capture \
    target/fw_unpacked/bank0_CODE.bin target/fw_unpacked/bank0_SRAM.bin --eeprom P.eeprom --out BULK
# DIR: arm/bank0_*.bin, arm/eeprom-organ.bin = P.eeprom, FX/, PNO/, boot_log.jsonl
NS4_LLE_BOOT_POOLS=1 NS4_LLE_DM_TRACE=fx1:C0458:64 NS4_LLE_DM_TRACE_FILE=T \
    target/release/lle_golden --dir DIR --scenario pno-key --ticks 6000 --write --pins PINS --wav WAV
python tools/lle_fx_bus.py links WAV/pno-key_6000
python tools/lle_fx_bus.py gain T WAV/pno-key_6000.wav
```

The `--value 0` of `patch` is the stored keyboard-sync value of these programs, except where the program stores another.

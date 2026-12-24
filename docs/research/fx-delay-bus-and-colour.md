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

## 2. The bus scale: the gain after the bus is partly known, the scale at the delay input is not

| Measurement | Value | Tag |
|---|---|---|
| Host peak over the peak of the loudest FX1 bus buffer (`B3 Old Forest`, 6,000 ticks, `lle_fx_bus.py gain`) | 0.1865 (0.007757 / 0.04160): the master word `0x3E3F1412` = 0.1866. `DAC = 2 * host = 0.3732 * bus * post-bus fader`, and the fader `(v / 127)^2` is 1 on this program ([fx1-stage-gains](fx1-stage-gains.md)). It is not 1 on every program: `Smooth_Lead` has fader 0.559551 ([census CSV](data/lle-fx1-census.csv), `8:Bank_A_Smooth_Lead`) | VERIFIED (LLE, one program) |
| Final output comparison (`lle_fx_bus.py scale`, note 60 velocity 100): LLE host over `0.1866 *` the native render's peak. `B3 Old Forest` 0.007757 / 0.3084, `Farfisa II` 0.016812 / 0.4785 (host and native peaks; no bus peak was recorded for `Farfisa II`) | 0.135, 0.188 | EMPIRICAL |

**Neither figure is the bus over the engine sample at the delay input**, which is what the delay needs:

- The native render's peak is its **final output**. The native engine runs its effects before `mix_frame` applies the layer fader and the bus gain, and the master stage follows, so this ratio moves with the fader while the delay input does not.
- No ratio is given for piano or synth. The piano's native scales are counted in different units (0.55 per level word; 0.7464 per SMP gain word, whose voices also carry the hold gain 0.21875, `piano/smp_unit.rs`), and whether the FX1 SMP bus words (2.85, D475) sit before the delay input was not composed.

Settling it needs the same stroke read at the two delay inputs: the LLE bus buffer at the delay stage, and the native chain's input frame. **Open.**

## 3. How much the scale matters to the delay

`cargo test -p nord-core --lib tests_delay_bus_scale -- --nocapture`: the engine delay (`delay_line`, feedback 0.8, 20 ms), each `delay_filter` mode, run with its samples scaled to each candidate and back; level of the difference after the burst, in dB.

The two "Bus / engine" values are illustrative candidates a factor of 20 apart: 2.68 is `1 / 0.3732` (an engine sample taken as the DAC fraction, fader 1), 0.135 the `B3 Old Forest` final-output figure. Neither is established at the delay input (section 2).

| Burst level | Bus / engine | Mode | Off | Low-pass | High-pass | Band-pass |
|---|---|---|---|---|---|---|
| 0.05 | 2.68 | Digital | -54.1 | -24.5 | -55.1 | -23.8 |
| 0.3 | 2.68 | Digital | -74.4 | -60.0 | -74.3 | -60.1 |
| 0.05 | 0.135 | Digital | -21.2 | **-1.8** | -21.9 | **-2.2** |
| 0.3 | 0.135 | Digital | -46.5 | -16.8 | -47.5 | -17.6 |
| 0.05 | 2.68 | Analog | -45.9 | -23.1 | -47.4 | -23.7 |
| 0.3 | 2.68 | Analog | -31.2 | -30.9 | -32.7 | -36.3 |
| 0.05 | 0.135 | Analog | -20.4 | **-2.0** | -21.1 | **-2.4** |
| 0.3 | 0.135 | Analog | -36.3 | -16.4 | -37.8 | -17.9 |

The low-pass and band-pass lose more in the loop, so the level ratio works harder and its floor is reached sooner. **With them on, a quiet delay depends strongly on the scale.**

In the delay, the level stage's floor and cap and the Analog shaper see the absolute level; its line also stores 16 bit short floats, whose step is relative to the value. `CHOR` and `SPACE` were **not** run at another scale: that they do not depend on it is **ASSUMED** (they have no floor or shaper that the notes know of, and `SPACE` also stores short floats).

## Implications

- The wiring premise of `--fx-delay-fb-chorus` and `--fx-delay-fb-space` is confirmed against the firmware: the ARM links them after the delay. D1223 and D1227 still keep both off until a hardware recording shows the colour, and that condition stands. Their independence of the bus scale is ASSUMED.
- `delay_line` and `delay_analog_fw` depend on the bus scale: little with the filter Off or High-pass, strongly for quiet signals with Low-pass or Band-pass if the scale is far under 1. Which row of the table below applies to each path is not known.

## Follow-ups

1. Matching taps at the delay input, LLE and native, per source path.
2. A hardware recording of one short note with a feedback effect.
3. The same ARM-linked check for `VIBE`, `FLAM`, `ENS`.

## Reproduce

```bash
cargo build --release -p nord-tools --bin lle_golden
cargo build --release -p nord-core --bin ns4
# the native level of the same program and note
target/release/ns4 render-patch "B3 Old Forest.ns4p" --note 60 --velocity 100 --frames 17000 --hold 17000 --wav native.wav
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
python tools/lle_fx_bus.py scale WAV/pno-key_6000.wav native.wav
```

The `--value 0` of `patch` is the stored keyboard-sync value of these programs, except where the program stores another.

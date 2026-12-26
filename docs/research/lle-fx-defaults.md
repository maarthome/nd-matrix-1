# The LLE at the firmware's FX behaviour by default

- **Checked:** 2026-12-26, OS v1.66, `main` at `3332c278`, release binaries.
- **Sources (local, never committed):** the v1.66 ARM and DSP images and boot EEPROM ([native-vs-lle-full-sound](native-vs-lle-full-sound.md) s6), the factory bank, `tools/lle_full_census.py`, `tools/lle_census_metrics.py`, `fx_same_input --split`, `lle_layer_solo`.
- **Question:** can the opt-in FX paths of the LLE be the default, and why did some programs get worse at the firmware FX rate (D1520)?

Every number is **EMPIRICAL**: one deterministic run each, native against the LLE, no hardware.

## 1. FX pass rate

### 1.1 The programs that got worse

Gaps are native minus oracle. "Dry" is effects off, which the rate does not change.

| Program | Dry level gap | Wet level gap, half rate | Wet level gap, firmware rate | Cause |
|---|---:|---:|---:|---|
| Flammable AT | 14.3 | 11.1 | 14.5 | The source gap. At half rate the effects hid 3 dB of it |
| Unclocked Pad | 26.5 | 19.1 | 28.4 | The source gap. At half rate the effects hid 7 dB of it |
| Crackle n Pd Whl | 13.7 | 15.8 | 24.8 | Native HP24 an octave low (1.3) |

### 1.2 One effect at a time (same input into both chains)

Flammable AT, what each effect changes against the dry signal, level in dB:

| Effect | Oracle, half rate | Oracle, firmware rate | Native |
|---|---:|---:|---:|
| Amp | -1.4 | -3.7 | -3.8 |
| Delay | -0.4 | -1.4 | -1.5 |

At the firmware rate the oracle and the native port agree within 0.2 dB.

### 1.3 HP24 on a synth unit

Crackle n Pd Whl, synth layer A alone, the `HP24` amp only:

| Side | Level change dB | Colour change dB |
|---|---:|---:|
| Oracle, half rate | +2.0 | 17.0 |
| Native | +2.0 | 17.0 |
| Oracle, firmware rate | -7.6 | 21.5 |
| Native with the cutoff index raised by 12 (one octave; local edit, not committed) | -8.4 | 21.5 |

A synth unit handles 4 frames a call at `2F` ([fx-unit-rates](fx-unit-rates.md)), which left `LP24` unchecked. The pair has no rate word, so its corners follow the unit rate. The native port runs it at `F` (D314), an octave low on synth units. The half rate oracle had the same fault, which is why the two agreed. The native port is not changed here.

## 2. FIR0 (synth Amp Sim images)

The seven factory programs with a synth Amp Sim, both sides with effects on, firmware FX rate. Colour and level are native minus oracle, dB.

| Program | Colour, FIR off / on | Level, FIR off / on |
|---|---:|---:|
| Jazz Guitar II | 15.8 / 4.6 | +0.3 / -1.3 |
| J3 Soul Lead | 25.2 / 7.0 | +4.7 / -5.0 |
| OD Rock Bass | 19.9 / 2.9 | +8.6 / +3.0 |
| Texas Nights J3 | 16.1 / 2.3 | +18.9 / +5.3 |
| Vibra Spin Whl | 13.3 / 5.1 | +5.8 / +2.7 |
| Vintage Strings | 11.5 / 3.2 | +21.0 / +5.2 |
| Silent Upright | oracle silent / 6.2 | oracle silent / +25.3 |

`--dsp-threads 4` gives the same WAV as one thread (J3 Soul Lead). The chain finishing before the next pass stays ASSUMED.

## 3. PRU0 delay path (full-wet delays)

No environment variable set, the census as it runs by default. Score against native (1 is inside every limit).

| Program | Before (path off) | Default now |
|---|---|---|
| J3 Super Sawz (synth) | oracle silent | 2.41 |
| RoomUpright Whl, DistantGrand (piano) | oracle silent | oracle silent (bus tap, assumed routing: no path) |
| RoomUpright Whl, DistantGrand with `--piano-post-stage` | oracle silent | 1.80, 1.23 |

The two piano programs need the firmware routing, which a piano reaches only with the SMP gate stand-in (`--piano-post-stage`, ASSUMED), so that stays opt-in. The order of the PRU blocks against a pass and FX core 2's buffer offset stay ASSUMED ([lle-pru-delay](lle-pru-delay.md) s2).

## 4. To Rotary and the routing default

| Program | Before | Default now |
|---|---|---|
| Rotor Clav (census) | oracle silent | score 1.50 |
| Rotor EP (census) | oracle silent | score 1.23 |
| Vintage Vox J3, Vox DC5 (`lle_engine_run`, no `--fx-routing`) | silent | audible |
| The same with `--fx-routing assumed` | silent | silent |

- To Rotary: the ring sizes, the rotary input routine and the ARM's send gains are from the images ([lle-piano-to-rotary](lle-piano-to-rotary.md)). The wire from the FX transmitter to PNO core 1 stays ASSUMED, as the pairing of every ring of the firmware routing does. It is on in the census because the alternative is a silent program; `NS4_LLE_TO_ROTARY=0` opts out.
- Vox and synth: the assumed routes deliver no organ and no synth voice bus to the FX cores, so the firmware routing is the `lle_engine_run` default.
- Not changed: `lle_golden` (`NS4_LLE_FW_ROUTING=1` stays opt-in, its replay matrix does not run the routing hook), and the piano on the firmware routing (`--smp-gates`, a stand-in).
- The firmware routing hook ties all nodes, so `--dsp-threads` runs one pass at a time there; with the firmware FX rate a run does twice the FX passes.

## Implications

- The firmware rate is the default with `--fx-routing firmware`. `NS4_LLE_FX_FW_RATE=0` opts out.
- The 2:1 output step and the one tick timing between cores stay ASSUMED (D1520).

## Follow-ups

- `NS4_LLE_FX_FIR=0` opts out of the FIR.
- `NS4_LLE_PRU_DELAY=0` opts out of the PRU0 path.
- `--fx-routing assumed` and `NS4_LLE_TO_ROTARY=0` opt out of the routing and the rotary loop.
- Run the native `LP24` / `HP24` of synth units at `2F` (bean `ns4-lph2`).

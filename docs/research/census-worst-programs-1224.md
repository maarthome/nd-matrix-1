# The worst non-synth programs of the 2026-12-24 census, and the silent ones

- **Checked:** 2026-12-24 (`main` @ `fdd6589e`, OS v1.66, release build)
- **Sources (local, never committed):** `Nord Stage 4 Factory Restore RevK v1.66.ns4b`, the v1.66 LLE images of [native-vs-lle-full-sound](native-vs-lle-full-sound.md) s6, `tools/lle_full_census.py`, `tools/lle_census_metrics.py`, per-effect and per-layer copies of the programs. Census rows: branches `research/census-1224-part1..8`.
- **Question:** why do seven programs top the census, and why is the oracle silent on six?

Every number is **EMPIRICAL**: one deterministic run, core against the LLE, no hardware recording. Scores are those of `lle_census_metrics.py` (1.0 is one limit).

## 1. Short answer

1. All 13 rows reproduce on `main` to the digit.
2. No program needs a new port. Each gap is covered by an existing opt-in, an open pull request, or a fault of the oracle.
3. All six silent rows are oracle limits or an amp setting under the silence floor.

## 2. Worst programs

"Half rate" is the census oracle. "Firmware rate" adds `NS4_LLE_FX_FW_RATE=1` (D1520).

| Program | `main`, half / firmware rate | With the fix, half / firmware rate | Cause | What closes it |
|---|---|---|---|---|
| TapePiano AT (C) | 9.40 / 8.60 | 4.30 / 4.38 | raw filter type 3 (LP+HP) plays as LP12 | `--synth-stage3` (D177, opt-in) |
| Wooden Queen (F) | 7.72 / 7.25 | 3.50 / 0.97 | pitch envelope stops at half level, the note sounds an octave up; then FX at half rate | open PR #1525, then the firmware-rate oracle |
| Clav LFO Wah Whl (B) | 6.76 / 6.76 | 2.48 / 2.48 | native 80 ms release against the firmware's shaped fall (tail +67.6 to 0.0 dB) | `--firmware-piano-shaped-release` (opt-in). The rest is Wah behind the piano tap (oracle limit) |
| OD Rock Bass (F) | 6.25 / 4.80 | none | effects off the two agree (colour 0.2 dB); comp and reverb add the same level to 0.1 dB; Amp is s4 | oracle (s4) |
| Tines Layer (A) | 5.78 / 5.55 | 0.63 / 0.57 | FM and filtered layers of the default engine | `--synth-fw-fm --synth-wave-tables` (opt-in) |
| Vintage Strings (F) | 5.70 / 4.80 | none | comp adds +4.7 dB on both sides; Amp is s4; one stand-in sample serves three layers | oracle (s4) |
| Jazz Guitar II (A) | 5.62 / 4.03 | 5.53 / 3.95 | effects off the two agree (colour 0.2 dB); the oracle's delay is stereo, native mono; Amp is s4 | `--fx-delay-fb-chorus` (opt-in) gives the width (oracle 2.6 dB, native 1.7, delay alone); the rest is s4 |

No default changes: each switch above lacks a hardware recording (D22).

## 3. The six silent programs

Each was rendered with one effect kind at a time.

| Program | Silent with only | Setting | Reading |
|---|---|---|---|
| Rotor Clav, Rotor EP (D) | Amp | amp mode 7, To Rotary | the piano oracle configuration loads no rotary |
| DistantGrand (F), RoomUpright Whl (E) | Delay | mix 127, 20 ms | the dry path is muted by the mix law and no echo comes out (also over 2 s on DistantGrand) |
| J3 Super Sawz (E) | Delay | mix 127, 20 ms | the same on the firmware routing |
| Silent Upright (F) | Amp / EQ | Small II, bass, mid and treble -15 dB | the synth layer lands at -91 dBFS, under the -90 floor; native is -53, 27 dB over it after the census offset. Not attributed beyond the Amp block |

Why the oracle returns no echo is open.

## 4. The oracle's Amp on a synth layer

With only Amp on, the oracle's output of OD Rock Bass and Jazz Guitar II (note at 262 Hz) holds lines at `n x 2712.6 Hz` plus and minus 262 Hz (`2712.6 = F / 16`), the first pair 1 and 3 dB under the note. At the census's half FX rate the lines sit around multiples of `F / 32`. The effects-off renders have none. Vintage Strings shows the same third-octave pattern.

- A time-invariant cabinet and a drive cannot produce these lines from a 262 Hz note, so this is taken as a fault of the harness's block scheduling (**ASSUMED**: the faulty step is not found).
- `NS4_LLE_FIR_ACCEL` off gives the same samples.
- Amp modes 1 to 6 on a synth layer are therefore not judged by this oracle. An EQ-only Amp block (Wooden Queen) matches to 0.1 dB in level.

## 5. Census flags

`lle_census_native` now writes `oracle_limits` to its index and `lle_census_metrics.py` puts them in `flags`. Scores and groups are unchanged, and so are the native renders (byte-identical on the 13 rows).

| Flag | When |
|---|---|
| `piano_to_rotary` | a piano-only program sends a piano layer To Rotary |
| `delay_full_wet` | a compared layer's delay mix is at the top |
| `synth_amp_model` | a sounding synth layer runs an Amp Sim (modes 1 to 6) |

## Implications

- Ranking by score mixes engine gaps with oracle faults. Read `flags` before picking a row.
- A census meant to judge effects should run with `NS4_LLE_FX_FW_RATE=1`.
- The FM, LP+HP and shaped-release switches each remove a large gap on these programs. A default flip is the owner's decision.

## Follow-ups

- Find the oracle step behind s4 and s3's missing echo (bean `ns4-orcl`).
- A hardware clip for each switch of s2.

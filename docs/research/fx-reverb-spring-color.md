# `kRvbColor` on the Spring reverbs (`kRvbType` 0, 1)

- **Checked:** 2026-12-22
- **Sources (local, never committed):** OS v1.66 update (`bank0_CODE.bin`, `bank0_SRAM.bin`, FX core 2 flat SRAM), the `unicorn` ARM harness (`tools/fx_clients.py`, `tools/arm_edit_capture.py`), the `sharc-fx` oracle. Committed: derived words only.
- **Question:** OQ21c: which words do Dark and Bright write on the Spring reverbs, where are they in the `FwReverb` context, and does the port reproduce them?

## 1. Short answer

| Result | Tag |
|---|---|
| Dark and Bright write `c[12..=16]` (the output filter) on both types; type 1 Bright also writes `c[-11]` | VERIFIED |
| Context base of the probe's synth row is `c[0] = 0xB243A`: all 39 type words of both types equal the port's at colour Normal | VERIFIED |
| Synth units 0 and 6 and organ unit 3 write the same colour words at the same offsets | VERIFIED (run) |
| The colour stays across a `kRvbType` 0 / 1 change, and Normal writes the type words back | VERIFIED (run) |
| Port equals the oracle word for word (40-bit path, noise, 3000 calls, 4 type and colour cases); the `f32` path is at 91 to 96 dB SNR | VERIFIED |

The words are in [data/fx-reverb-spring-probe.csv](data/fx-reverb-spring-probe.csv) (captured for [reverb-leftovers](reverb-leftovers.md)); `tools/fx_rvbcore_gen.py` turns the difference against the type words into `COLOUR_WORDS`.

## 2. What it does

Impulse response of the ported routine, mean energy per band against Normal (amount 127, first 2 s):

| Type, colour | 80 to 300 Hz | 0.5 to 2 kHz | 4 to 12 kHz | total |
|---|---|---|---|---|
| 0 Dark | -0.1 dB | -4.4 dB | -6.5 dB | -3.9 dB |
| 0 Bright | +0.1 dB | +4.6 dB | +6.2 dB | +4.8 dB |
| 1 Dark | -0.1 dB | -3.2 dB | -4.8 dB | -3.9 dB |
| 1 Bright | +0.4 dB | +8.2 dB | +10.6 dB | +9.7 dB |

## Implications

- `FirmwareFx::spring_color` (`--fx-spring-color`, off by default) runs these words. With it off the Spring reverbs stay Normal for every colour, as before.
- Factory programs with Dark or Bright on a Spring reverb: up to 14 ([fx-native-census](fx-native-census.md)).

## Follow-ups

- A default flip needs the D22 / D136 guard run and an owner decision.

## Reproduce

```bash
python tools/fx_rvbcore_gen.py
python tools/fx_rvbcore_golden.py DIR/core2_sram.bin > crates/nord-core/src/fx/tests_fw_rvb_golden_data.rs
cargo test -p nord-core --lib fw_rvb
```

## What a default flip would move (factory sweep, 2026-12-23)

`main` at `a58ec688`, 384 factory programs, `optin_sweep` (2 s, C3 G3 E4 C5 at velocity 100) with `NS4_WAVE_TABLES` = OS v1.66, default against `--fx-spring-color`. No default changes here; the flip is the owner's decision.

- **14 programs change**, 370 are bit identical. No NaN, Inf, new silence or new clipping. Two programs that already clip move: `Solo n Walk B3` 23 to 27 samples, `B3 Shade` 42 to 21.
- RMS moves by 0.7 dB at most; only two programs move more than 0.2 dB.
- The window is 2 s, shorter than a Spring tail (about 5.6 s).

| Program | RMS, dB | peak, dB | difference signal against the render, dB |
|---|---:|---:|---:|
| Bank F/Vintage Strings | -0.68 | -0.27 | -10.6 |
| Bank A/B3 Shade | -0.24 | +0.00 | -23.3 |
| Bank A/The Gospel II | +0.12 | +0.05 | -27.0 |
| Bank B/Blues Amp Mk I | -0.07 | +0.00 | -29.9 |
| Bank B/Roto EP Ondre J | -0.04 | -0.27 | -25.4 |
| Bank C/B3 70s Rock | -0.01 | +0.00 | -35.2 |
| Bank B/Solo n Walk B3 | +0.01 | +0.00 | -40.0 |
| Bank F/OD Rock Bass | +0.01 | -0.02 | -40.1 |
| Bank E/Spin Wurly II | +0.01 | -0.01 | -40.2 |
| Bank B/Taped Wurly | -0.01 | -0.02 | -40.4 |
| Bank E/Snappy D6 | +0.01 | -0.04 | -39.5 |
| Bank A/Vintage Vox J3 | -0.00 | -0.01 | -38.4 |
| Bank D/Amped Phase Clav | -0.00 | +0.00 | -46.8 |
| Bank A/Bright Vibe Mk I | -0.00 | -0.01 | -33.4 |

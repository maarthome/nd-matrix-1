# Synth Filter Drive: the stage after the filter

- **Checked:** 2026-12-23, OS v1.66.
- **Sources (local, never committed):** full-machine run `lle_engine_run` with the factory program `80s Sci-Fi` and copies differing only in the two Drive bits; `sharc-disasm` of the PNO core 2 image; ARM emulation of `Edt_Syn_kFltDrive` and the sender at `0xC01CCF84`.
- **Question:** where does the firmware apply Filter Drive 0..3 (bean `ns4-96r4`, 80 factory programs)?

## Findings

| Fact | Evidence |
|---|---|
| Drive is not in strip word 1: that word is the filter type stage plus a global byte | disassembly of `0xC01CCF84`; the live edit changes no word in the ARM emulation |
| The recall stores Drive in the ARM strip (`+0x78`) | write watch at `0xC0017C0C` |
| Drive 0..3 arrives as `DM(0xE002A/B)` = gain and `DM(0xE002C/D)` = level (voice 0; stride `0x3E`) | `--dump-msgs` of the four copies: nothing else differs in the words to ORG and PNO core 2 |
| PNO core 2 reads them at pc `0x127CEE`, `0x127D13`, `0x127D7B`, `0x127D9F`: gain, table lookup with linear interpolation, oversampled | `--rwatch`, disassembly |
| The table is at `DM(0xC06DF)`, a soft, asymmetric saturator, slope about 2.73 at zero | 129 probed words |

| Drive | gain | level | small-signal gain (`gain * level * 2.73`) |
|---|---|---|---|
| 0 | 0.9 | 0.46 | 1.13 |
| 1 | 1.5 | 0.28 | 1.15 |
| 2 | 2.5 | 0.20 | 1.37 |
| 3 | 4.0 | 0.16 | 1.75 |

The curve fit is `a tanh(b1 u + b2 u^2 + b3 u^3)` per side, max error 0.0025 of full scale (`synth/fw_voice_drive.rs`). The table is not copied (D128).

## Port (opt-in `--synth-filter-drive`)

`y = level * T(gain * x)` on the filter output, before envelope and velocity, strip chain only.

Factory bank, every fourth program: 72 of 96 change, -0.9 to +2.2 dB RMS (mean +0.6), no NaN, Inf or clipping. Default `render_hash` unchanged.

## Implications

A default flip changes most strip-chain programs, because the chip runs the stage at Drive 0 too.

## Follow-ups

- ASSUMED: the level word scales the table output, the stage sits before the envelope multiply, and the filter output is in the table's units.
- Not done: comparison of audio with the chip or hardware (the full-machine run does not gate a synth note), the chip's oversampling filters, `synth_validate.py` numbers.
- The second table next to it (`DM(0xC02DE)`) is the Ladder24 shaper.

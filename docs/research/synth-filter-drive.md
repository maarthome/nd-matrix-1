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

`y = level * T(gain * x)` on the filter output **times the amp envelope and key velocity**, before the layer level, strip chain only. The first port applied the stage before the envelope (ASSUMED); the audio below refutes that.

## Audio comparison with the LLE

Six single-layer factory programs, each re-saved with Drive 0, 1, 2, 3 (nothing else changed), effects off, one note C4 velocity 100, ticks 1500 to 9500. LLE as in [native-vs-lle-full-sound](native-vs-lle-full-sound.md); native with the switch. Level of the held note in dB relative to Drive 0 (Drive 1 / 2 / 3); "release" is Drive 3 over Drive 0 in 5 ms windows more than 10 dB under the peak (EMPIRICAL, one run each).

| Program | Filter | LLE | Native | LLE release | Native release |
|---|---|---|---|---|---|
| 80s Sci-Fi | Ladder24 | +0.1 / +1.4 / +3.1 | +0.1 / +1.4 / +3.2 | +3.7 | +3.7 |
| Classic Syn Bass | Ladder24 | -0.0 / +1.1 / +2.2 | +0.0 / +1.2 / +2.4 | +3.8 | +3.8 |
| Crunch Synth | LP12 | +1.9 / +2.8 / +2.0 | +0.0 / +1.3 / +2.8 | +5.0 to +5.5 | +3.8 |
| Burning Lead | LP24 | +1.1 / +0.8 / -1.3 | -2.4 / -4.5 / -6.1 | few windows | few windows |
| Scream Lead AT | Ladder24 | -4.3 / -7.2 / -9.2 | +0.0 / +1.3 / +2.8 | +3.6 to +3.8 | +3.8 |
| Dramatic Opening | Ladder24 | -0.3 / +0.0 / -0.2 | +0.1 / +1.6 / +3.8 | not compared | not compared |

- **Order (VERIFIED, run):** in the LLE the Drive 3 to Drive 0 ratio returns to the small-signal value (`1.75 / 1.13`, +3.8 dB) as the note decays, so the envelope acts before the stage. On `Scream Lead AT`, saturated at full level, re-saving with amp velocity setting 3 and playing velocity 30 moves the ratio from -9.2 to -6.6 dB (Drive 3 level unchanged): velocity acts before it. Layer level `0.2` leaves the ratio at -9.2 dB: the layer level acts after it.
- **Level word (VERIFIED, run):** those -4.3 / -7.2 / -9.2 dB are `20 log10` of the level words over `0.46`, to 0.1 dB.
- Where the steps differ, the level reaching the stage differs: `Scream Lead AT` is a SUPER wave whose default stand-in is far from the chip (mean band gap 36 dB with or without the switch), `Dramatic Opening` renders 34 dB low natively, and the SHAPE programs are louder or quieter at the stage than in the chip. None of this is the drive stage's own law.
- With the switch, `Burning Lead` at Drive 0 moves away from the LLE spectrum (mean band gap 8.5 to 14.3 dB) and at Drive 3 toward it (26.5 to 5.4 dB).

## Factory use

Programs with a sounding synth layer: 278, with 554 layers. Drive 1 to 3: **77 programs, 106 layers** (Drive 1: 75, 2: 19, 3: 12 layers). Every strip-chain layer changes with the switch, because the stage runs at Drive 0 too. Every fourth factory program, pianos muted: all 72 with a synth layer change, -0.3 to +4.4 dB RMS (median +1.0), no NaN, Inf or new clipping. Default `render_hash` unchanged.

## Implications

A default flip changes most strip-chain programs, because the chip runs the stage at Drive 0 too.

## Follow-ups

- The port does not make the 2nd harmonic the LLE and a recording show on a filtered square ([synth-pluck-hardware-vs-lle-drive-envelope](synth-pluck-hardware-vs-lle-drive-envelope.md), 2026-12-23).
- ASSUMED: the filter output is in the table's units, and the engine's voice gain and filter type factor act after the stage.
- Not done: comparison with hardware, the chip's oversampling filters.
- The second table next to it (`DM(0xC02DE)`) is the Ladder24 shaper.

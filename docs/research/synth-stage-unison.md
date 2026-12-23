# Unison on the firmware stage waves

- **Checked:** 2026-12-23, OS v1.66.
- **Sources:** the committed numbers [data/synth-p-words.csv](data/synth-p-words.csv) (ARM apply function run, [synth-p-writer](synth-p-writer.md)) and the LLE captures of [wave-lle-p-words](wave-lle-p-words.md). No new firmware run; `program_sweep` over the local factory bank for the effect.
- **Question:** what does `kOscUnison` do on the ANALOG waves the engine plays with a firmware stage (audit G02: 95 programs where the knob does nothing)?

## Result

| Item | Finding | Tag |
|---|---|---|
| Words | Unison reaches the P block as `a` (lane weights and `P[16]`) and `b` (lane and second-oscillator detune) | VERIFIED (ARM run, synth-p-writer s4) |
| `a = b = Unison` | the saw type rows with this mapping equal the LLE words at Unison 0..3, ratios, weights and gain (`the_saw_mix_equals_the_words_the_lle_holds`); SUPER at Unison 3 holds the `a = 3` weights in the LLE | VERIFIED for those captures; ASSUMED for the other stage types |
| Noise stages (types 46 to 48) | The four lane states share one noise seed, so Unison is mono and about 2.3 dB louder | ASSUMED, open |
| Single-oscillator stages | Unison 1: two lanes 2 cents apart, mixed by `cos, sin(pi / 8)`. Unison 2, 3: a second oscillator pair, `P[16]` down 3 dB | VERIFIED words |
| MULTI, SUPER | the same rows enter the existing word-fed stages, which write both lanes (below) | VERIFIED words and routing |

## In the engine

Opt-in `--synth-stage-unison` (`synth/p_unison.rs`): up to four stage states per voice (two oscillators, two lanes), lane x left and lane y right. MULTI and SUPER keep one stage state with both lanes. Default unchanged (same `render_hash`).

Factory bank, every fourth program (96): 22 change, level `-2.0 .. +0.8` dB (mean `-0.06`), no NaN, Inf or clipping.

## Lane y of MULTI and SUPER

The port first computed lane x only, so MULTI and SUPER stayed mono under the switch. The stage models `synth_stage_unison.py` and `synth_stage_super2.py` (320 of 320 oracle words each, both lanes) give output lane `i` the voice of lane `i` with weight `group[i]` and the voice of the other lane with `group[3 - i]` (VERIFIED):

```text
x = P[16] Sum_j (P[-16 + 4j] s_xj + P[-13 + 4j] s_yj)
y = P[16] Sum_j (P[-15 + 4j] s_yj + P[-14 + 4j] s_xj)
```

| Unison | MULTI 0..5 | SUPER 0..4 |
|---|---|---|
| 0 | mono | mono |
| 1 | mono (own and cross weights equal) | stereo through the second voice's weights |
| 2, 3 | stereo | stereo |

Against the LLE, one note per program, effects off, width as side over mid in dB (`tools/lle_full_census.py`, `lle_census_native --synth-stage-unison`, `lle_census_audio.measure`; EMPIRICAL, one run):

| Program | Layers (category, wave) | LLE | Switch off | Switch on | On, every voice starting at phase 0 |
|---|---|---:|---:|---:|---:|
| Andromeda | MULTI 1 | -8.4 | -30.0 | -10.6 | -6.7 |
| Dyn Octave Pad | MULTI 4 | -8.7 | -30.0 | -8.5 | -8.4 |
| Rising Sun | MULTI 2 | -9.2 | -8.5 | -9.1 | -11.4 |
| Silk Pad | SUPER 0 | -7.2 | -30.0 | -1.2 | -10.1 |
| Super Org Punch | SUPER 2 | -22.5 | -30.0 | -2.3 | -8.7 |
| Mega Line Whl | MULTI 1, SUPER 1, SUPER 0 | -10.8 | -30.0 | -3.6 | -10.2 |

`-30.0` is the floor (mono). The switch moves the level by 1.3 dB at most. MULTI widths follow the LLE. SUPER comes out 6 to 20 dB wider than the LLE, mostly from the start phases: the engine starts the sixteen voices spread (`FwStageState::staggered`, ASSUMED for a free running phase), and a temporary build starting every voice at 0, which a freshly booted oracle probably does, is within 3 dB on five of the six. Super Org Punch stays 14 dB wide of it, and it also has a level gap of 18 dB from another cause, so its width cannot be attributed. The start phases are unchanged: they also set the default render, and a booted emulator does not show what free running voices do.

## Not covered

- No LLE tap of a single-oscillator stage with Unison above 0, and no hardware recording: the lane-to-output routing is the reading of the WAVE stage (`fw_wave.rs`), not traced per stage.
- Start phases of the added lanes and oscillators are the engine's unison phases (ASSUMED; free running in the DSP).
- SUPER 2..4: the word mix has no golden vectors; lane y is pinned to lane x by the mirror symmetry of the model.
- SAMPLES and FM layers (audit G04) and the waves without a stage (they keep the VA unison) are unchanged.

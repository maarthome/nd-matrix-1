# Full-sound gaps against the LLE, ranked by cause

- **Checked:** 2026-12-23 (`main` at `70c05759`), OS v1.66, release build.
- **Sources (local, never committed):** factory bank and OS v1.66 images, set up as in [native-vs-lle-full-sound](native-vs-lle-full-sound.md) section 6. Tools: `tools/lle_full_census.py`, `tools/lle_census_metrics.py`, `tools/lle_census_ablate.py`, `tools/lle_census_variants.py`, `tools/lle_fx_same_input.py`. Data (numbers and program names only, D20, D128): [full census](data/native-vs-lle-full-sound-2026-12-23.csv), [ablation](data/native-vs-lle-ablation-2026-12-23.csv), [switches](data/native-vs-lle-switches-2026-12-23.csv), [same-input FX](data/fx-same-input-2026-12-23.csv).
- **Question:** which work closes the most audible difference between the native default and the LLE now, and how many programs does it reach?

Every number is **EMPIRICAL**: one deterministic run, one note (60, velocity 100, held 0.33 s). The oracle is not the instrument.

> **Being re-measured.** [The census CSV](data/native-vs-lle-full-sound-2026-12-23.csv) and [the ablation CSV](data/native-vs-lle-ablation-2026-12-23.csv) are new, and [the switch CSV](data/native-vs-lle-switches-2026-12-23.csv) is new but partial (the sweep is still running): fixed oracle ([D1317](../decisions/D1317-sample-tail-filter-is-opt-in-and-the-voice-buses-run-at-half-rate.md) and the organ fix of #1327) and `NS4_WAVE_TABLES` set. The text, tables and other CSVs below are still from the old run. Do not rank work from them.

## 1. Result

**372 of 384 programs compare; 359 are over at least one limit** (level 3 dB, colour 4 dB, tail 10 dB, width 10 dB). "Excess" below is the sum over programs and metrics of `max(|gap| / limit - 1, 0)`. The default has 1048 in total: synth programs 698, piano 356, sample 288, organ 70 (mixed programs count in each).

| Rank | Cause | Programs | Evidence | What to do |
|---:|---|---:|---|---|
| 1 | **Synth filter** (cutoff, envelope, drive, type gain) | 116 synth-only measured; 51 improve by over 2 dB colour with it off | Ablation: colour 7.2 to 3.7 dB, 39% of their excess | Section 4: `stage3`, `filter-gain`, `filter-drive`, `fw-env-law` |
| 2 | **Synth unison** | 71 synth-only with unison | Ablation: median width gap 14.2 to 0.0 dB, level 5.9 to 3.6 dB, 24% of excess. 45 are over the width limit, 7 without unison | Native unison spread. `unison-weights` fixes level now; no switch fixes width |
| 3 | **Synth oscillator** (what is left with the filter off) | 116 | Median colour still 3.7 dB with filter off | Needs per-wave work. `fw-fm` and `wave-bank` make this census worse |
| 4 | **Organ source** | 36 | Effects-off colour median 10.6 dB on organ-only (23). No organ switch helps | Diagnose first (bean `ns4-fso1`) |
| 5 | **Sample**, plain programs | 19 | Effects-off colour 5.4 dB median | Small. Bean `ns4-fsm1` |
| 6 | **FX amp** (same input) | 156 one-source programs, 59 over a limit | [Same input](data/fx-same-input-2026-12-23.csv): 97 within, median colour 2.0 dB | `Twin` / `JC` voicing (bean `ns4-4p0s`) |
| 7 | **Piano source** | 145 (79 piano-only) | Effects-off colour 2.4 dB median on piano-only: close | Nothing urgent. Piano tail and level stay oracle-limited |
| 8 | **Synth LFO, vibrato, envelope amounts** | 113 | Ablation removes none of the excess (-2%) | Not a priority on this note; a 0.33 s note cannot test slow LFOs |

Not ranked because this oracle cannot judge them: EQ, modulation and delay (the FX core units run at half rate, [fx-same-input](fx-same-input.md) s6), sample programs with a layer octave or a stand-in sample (section 3), the master bus.

## 2. Census by group

| Group | Programs | Level dB | Colour dB | Tail dB | Width dB |
|---|---:|---:|---:|---:|---:|
| sources: synth | 115 | -1.3 | 10.5 | -0.9 | -0.7 |
| sources: piano | 67 | -1.1 | 3.9 | -10.4 | -0.1 |
| sources: piano+synth | 43 | +1.3 | 10.8 | -0.9 | -2.7 |
| oracle limit: sample octave | 39 | -1.2 | 14.3 | -2.0 | -1.3 |
| sources: sample | 32 | -0.4 | 8.4 | -2.1 | 0.0 |
| sources: organ | 20 | +2.3 | 10.3 | +1.1 | -0.8 |
| other engine mixes (sources) | 37 | | | | |
| effects | 10 | -1.1 | 6.6 | -8.9 | -2.5 |
| within limits | 9 | -0.9 | 2.8 | -5.5 | +0.1 |
| silent or failed | 12 | | | | |

Medians of the effects-on gaps, native minus oracle. Full tables: `tools/lle_census_metrics.py report --csv docs/research/data/native-vs-lle-full-sound-2026-12-23.csv`.

Largest synth gaps: `Dramatic Opening` level -45 dB, `Glow Chords Whl` -36, `Super Org Punch` -30, `Time Warp Saw` -26, `Short Chords` -25, `ZigZag Arp J3` -21, `Danceflr Peak MW` -20; `Synth Clarinet` colour 37 dB.

## 3. What changed since 2026-12-22

| Engine | Programs | Change | Cause |
|---|---:|---|---|
| synth | 115 | 7 better and 1 worse in colour; `Burning Lead` level +14 to 0 dB | native defaults |
| synth | 24 | native level moved, median -2.9 dB; 7 closer, 11 further from the oracle | native synth changes, [D1281](../decisions/D1281-synth-velocity-multiplies-and-osc-env-under-osc-ctrl.md) velocity among them (**ASSUMED**: not bisected) |
| sample | 56 | 26 worse and 8 better in colour | **oracle side**: oracle level moved in 30, native in 3 (SY flip, [D1213](../decisions/D1213-sy-once-per-pass-and-pitch-link-by-default.md)) |

The sample gap is concentrated in the 37 programs with a flag (layer octave or stand-in sample): effects-off colour 13.2 dB, high band -10.6 dB. The 19 plain ones: 5.4 dB, +1.8 dB. So the flagged ones are an oracle limit (**ASSUMED**: the stand-in feed still sends the zone of note 60, [sy-pitch-sport3](sy-pitch-sport3.md) s8).

## 4. Ablation: one synth sub-system off on both sides

116 synth-only programs, effects off. Only programs the ablation changes run.

| Off on both sides | Programs | Colour dB | Width dB | Level dB | Excess removed |
|---|---:|---|---|---|---:|
| filter | 116 | 7.2 to 3.7 | 8.2 to 9.2 | 5.0 to 4.3 | 39% |
| unison | 71 | 7.7 to 8.0 | 14.2 to 0.0 | 5.9 to 3.6 | 24% |
| LFO, vibrato, env amounts | 113 | 6.9 to 7.2 | 8.3 to 8.1 | 4.8 to 5.0 | -2% |

Medians of the absolute gaps.

## 5. Opt-in switches, scored against the same oracle renders

Each switch alone, on the programs of its engine, effects on. Better or worse: the program's excess moves by over 0.1. "Removed" is excess (default total 1048).

| Switch | Moved | Better | Worse | Removed | Gain is in | Note |
|---|---:|---:|---:|---:|---|---|
| **combo** of the six below marked + | 269 | 151 | 69 | 149 | level 85, colour 63 | 17% of the excess of the programs with a synth or sample layer (892) |
| + `synth-filter-gain` | 207 | 111 | 60 | 52 | level | gains fitted from the oracle (D195), so partly circular |
| + `synth-stage3` | 32 | 27 | 5 | 51 | colour, level | only filter type 3; best ratio |
| + `synth-filter-drive` | 268 | 113 | 66 | 31 | level, colour | |
| + `synth-unison-weights` | 29 | 26 | 0 | 20 | level | no program worse |
| + `synth-fw-env-law` | 110 | 52 | 34 | 18 | colour | |
| + `synth-knob-words` | 27 | 20 | 4 | 4 | colour | |
| `piano-keyup-fw` | 68 | 34 | 0 | 17 | tail only | the oracle's piano tail is not trustworthy, so weak evidence |
| `synth-lfo-unipolar` | 20 | 9 | 9 | 16 | level | few large moves |
| `synth-fw-filter` | 161 | 63 | 73 | 5 | | mixed |
| `synth-stage-unison` | 81 | 25 | 34 | 0 | | does not close the width gap |
| `firmware-piano-bus`, `firmware-piano-dyn-comp`, `firmware-piano-timbre` | 39 to 75 | 5 to 10 | 10 to 20 | -1 to -2 | | no gain |
| `leslie-firmware` | 18 | 4 | 10 | -6 | | worse |
| `firmware-all` | 37 | 11 | 24 | -67 | | worse (with the OS update file) |
| `synth-fw-fm` | 22 | 8 | 13 | -9 | | worse |
| `synth-wave-bank` | 15 | 4 | 10 | -13 | | worse; needs about 14 GB of RAM here |
| `organ-tone-firmware` | 28 | 10 | 17 | -56 | | worse |
| `piano-slew-fw` | 79 | 20 | 55 | -45 | | worse (piano tap is a stand-in) |
| `piano-smp-ring` | 79 | 14 | 62 | -83 | | same limit |
| `firmware-piano-chain` | 79 | 0 | 79 | -297 | | a level constant the unity piano tap cannot judge |

Envelope switches roughly cancel: `synth-fw-adr-law` -10 (225 moved), `synth-settled-rates` +4 (205 moved). No program moved, or under 3 excess either way: `synth-noise-row-oracle`, glide law, arp accent, arp range, octave limit, fixed osc ctrl, osc ctrl env velocity, synth sustain pedal, `sample-pitch fw`, FM unison, piano unison and timbre, master stage, FX defaults. Organ switches were compared with the wave-table run (they need the OS update file): B3 key queue, vibrato, click, level, tail and Farfisa change nothing more; `b3-processor` and `b3-bass-processor` -2.7.

With the OS update file (`NS4_WAVE_TABLES`, the app's normal case, D129) 24 programs move: 11 better, 11 worse, -11. The census itself runs without it.

`FirmwareFx` unit switches were not run: the oracle cannot judge them.

## 6. Limits

- One short note. Release, velocity, pedal, controllers, slow modulation are not covered.
- The limits and the excess score are a triage rule (**ASSUMED**), not a listening test.
- Switch gains are against the oracle only. A default flip also needs the guards of D22 and the owner.
- The synth gains of `filter-gain` come from constants derived from an oracle.
- `synth-wave-bank` and `firmware-all` were killed by a 14 GB memory limit with 4 jobs and rerun with 2.
- Ablation measures the gap that leaves with a sub-system, including its interaction with the others. The shares do not add to 100%.

## 7. Reproduce

Set up `DIR`, `BK` and the work directory `W` as in [native-vs-lle-full-sound](native-vs-lle-full-sound.md) s6. Start with a new, empty `W` (a directory is tied to the oracle that rendered it). Run `export NS4_WAVE_TABLES=/path/to/OS-CONTAINER` (the OS v1.66 container) before the first command and keep it for all of them: the ablation and switch tools stop when the engine no longer gives the census audio back.

```bash
cargo build --release -p nord-tools --bin lle_census_native --bin lle_engine_run --bin fx_same_input
uv run python tools/lle_full_census.py run --work W --lle-dir DIR --backup BK --jobs 4        # 764 runs, about 1.9 h on 4 cores
uv run python tools/lle_census_metrics.py measure --work W --out full.csv
uv run python tools/lle_census_ablate.py --work W --lle-dir DIR --backup BK --out abl.csv      # about 340 runs
uv run python tools/lle_census_variants.py --work W --backup BK --out sw.csv  # about 3 h; --only NAME for one
uv run python tools/lle_fx_same_input.py --work W --out-dir O --exe target/release/fx_same_input --csv fx.csv
```

## Implications

- Synth first: filter, then unison width, then oscillator. Effects and piano source gain little now.
- `synth-unison-weights` and `synth-stage3` are the safest default candidates; the combo gains more but makes 69 programs worse, so it needs a per-switch check.
- The sample programs need an oracle that feeds each layer its own zone before they can be ranked.

## Follow-ups

- Find why native unison barely changes the spectrum or width (bean `ns4-fsy1`).
- Check the 69 programs the combo makes worse, switch by switch.
- Diagnose the organ effects-off colour.
- Bisect the 11 synth programs that moved away in level since 2026-12-22.

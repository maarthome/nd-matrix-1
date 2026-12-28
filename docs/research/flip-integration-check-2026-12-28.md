# Integration check and stress rerun after the newer defaults

- **Checked:** 2026-12-28, `main` at `7398e4a6`, OS v1.66 (`NS4_WAVE_TABLES` set), release build, 4 vCPU cloud VM.
- **Sources (local, never committed):** factory bank v1.66; `program_sweep` (four notes, velocity 100), `click_sweep`, `stress_sweep`, `lle_full_census.py` (one note). Older builds: `bb314461` (2026-12-24), `43a9cf62` (last check).
- **Question:** over the 384 factory programs, do the newer defaults bring silence, NaN, clipping, clicks or CPU outliers, and does the LLE agree with the biggest movers? Closes the rerun of [flip-integration-check-2026-12-26](flip-integration-check-2026-12-26.md) and repeats [stress-sweep](stress-sweep.md).

All numbers are **EMPIRICAL**: the LLE is not the instrument, and no hardware clip was available. No constant was tuned and no default was changed.

## 1. "Without the new defaults"

Current code with these `--engine-flags`, which give the `FirmwareOptions` values of `bb314461`:

```text
--percussion-b3-only off --legacy-lp24-unit-rate --legacy-compressor-call-rate --legacy-delay-loop-latency
--legacy-chorus-ext40 --legacy-reverb-call-rate --legacy-pump-pedal --legacy-delay-fb-space --legacy-delay-fb-vibe
--legacy-delay-fb-ens --legacy-delay-fb-chorus --legacy-mod2-fw-rate --legacy-mod2-unit-words --legacy-reverb-f32
--legacy-piano-dyn-comp-law --legacy-piano-harpsichord-touch --legacy-piano-clav-release --legacy-piano-keyup
--legacy-piano-hold-decay --legacy-tap-tempo --legacy-output-limiter --legacy-master-volume-step --legacy-midi-cc
--legacy-piano-fx1 --legacy-sample-loop --legacy-program-kb-hold --legacy-synth-stage3 --legacy-pipe-velocity
--legacy-b3-chain-swell --legacy-synth-arp-step-law --legacy-synth-arp-late-key --legacy-gate-pattern-start
--legacy-synth-voice-pool --legacy-synth-sample-silence --legacy-synth-vibrato-law --legacy-synth-mono-hold-window
--legacy-sample-zone-select --legacy-sound-change-cut --legacy-synth-lfo-unipolar --legacy-synth-fw-lfo-gen
--legacy-synth-filter-drive --legacy-synth-fw-fm --legacy-sample-pitch --legacy-organ-level
--legacy-b3-percussion-soft-dry --legacy-b3-top-fold --legacy-leslie-rotor-period --legacy-synth-stage-unison
--legacy-pipe-steps --sample-voice-eq off --sample-vel-filter off --b3-scanner-only off
```

Changes with no switch remain (101 programs differ from the `bb314461` build, 9 over 0.5 dB: the pitch envelope and SUPER tables already covered on 12-26).

Two tool fixes were needed: `stress_sweep` lost some opt-outs when its preloads installed the file backed defaults, and `program_sweep` could not take most switches (now `--engine-flags`).

## 2. Health, four note sweep

| Build (default mode) | NaN / Inf / panic | Silent | Clamped programs, frames | Same, `--firmware-all` |
|---|---:|---:|---|---|
| `bb314461` | 0 | 0 | 12, 893 | 17, 3531 |
| `43a9cf62` | 0 | 0 | 8, 789 | 15, 6839 |
| `7398e4a6` | 0 | 0 | 3, 128 | 9, 6175 |
| `7398e4a6` without the new defaults | 0 | 0 | 12, 865 | 17, 3503 |

Still clamping by default: `Farfisa II` 121, `Unclocked Pad` 4, `Solo n Walk B3` 3. Under `--firmware-all` `B3 Shade` clamps 5026 frames (1942 without the new defaults, 5026 already on `43a9cf62`).

Level against "without": 381 programs change, 297 over 0.5 dB, 186 by 3 dB or more (median -0.72 dB). Against `43a9cf62`: 366, 263 and 56.

## 3. Biggest movers: cause and LLE

Cause is leave-one-out on 33 movers. LLE runs: note 60, velocity 100, firmware routing, 13 synth programs. "Colour" is the third octave gap, native minus LLE (lower is closer). Synth level is read only against the other synth programs of this oracle setup (about +10.5 dB).

| Program, change against "without" | Cause | LLE, default / with that switch off | Verdict |
|---|---|---|---|
| `Glow Chords Whl` +23.5 dB | `synth-stage3` +17.6, filter drive +3.8 | colour 2.3 / 19.4; level +12.0 / -18.7 | default agrees |
| `Danceflr Peak MW` +15.2 | `synth-stage3` +13.3 | level +8.7 / -8.4; colour 3.6 / 2.3 | default agrees |
| `Mirror Image Pad` -7.9, `Super Org Punch` -7.6, `Pillow Fight` -10.1 | `synth-stage3` | colour 5.2 / 9.1, 3.6 / 11.7, 2.1 / 8.4 | default agrees |
| `Dyn FM Keys` -9.0, `FM Cloud Whl` -8.2, `Rich FM Pad Whl` -8.0, `Gray Pad Whl` -10.6, `Synth Clarinet` -7.8 (vs `43a9cf62`) | `synth-fw-fm` | colour 1.8 / 22.5, 6.5 / 4.2 (wet 3.1 / 13.5), 2.1 / 15.7, 6.2 / 15.0; `Synth Clarinet` not run | default agrees |
| `80s Sci-Fi` +6.3, `Statement Syn Bs` +6.9 | `synth-filter-drive` | level +16.6 / +10.5, +16.5 / +9.5; colour equal | **disagrees**, bean `ns4-fdr4` |
| `Space Bass` +7.0 | filter drive +4.6, `delay-fb-space` +2.0 | level +9.7 / +5.7 | default agrees |
| `Short Chords` +10.2 | `synth-stage-unison` +7.7 | colour 13.4 / 8.3; level +3.0 / -7.1 | **partly**, bean `ns4-scu5` |
| Pianos -9 to -11 (`Spin EP Whl`, `Logical Wurly`, `Perfect Grand`, ...) | `piano-fx1` -7.4 to -8.1, Dyn Comp law, hold decay | not rerun (LLE agreed on 12-26) | as before |

Not attributed to one switch: `French Harpsi` -8.4 dB against `43a9cf62`, `Daft Lead` +6.9, `ZigZag Arp J3` +14.9.

## 4. Clicks (`click_sweep`, 384 programs)

| | Programs with a click | Events | Events over 0.25 full scale (programs) | Frames that would clip |
|---|---:|---:|---:|---:|
| Without the new defaults | 337 | 2781 | 113 | 247547 |
| Default | 219 | 947 | 66 | 136952 |

`params` events go from 985 to 138 and `retrigger` from 941 to 139. Some program changes got worse (parameters change under sounding voices, bean `ns4-pcx7`):

| Program | Step, without / default | Switch whose opt-out removes it |
|---|---|---|
| `Phil Pad` | 0.12 / 1.39 | `mod2-fw-rate` |
| `Saw Horn` | 0.38 / 1.17 | `mod2-fw-rate` |
| `J3 Super Sawz` | 0 / 1.01 | `synth-stage-unison` |
| `Taped Section` | 0.10 / 0.81 | `sample-pitch` |

`Statement Syn Bs` (0 / 0.75) and `PWM Strings` (0 / 0.66) were not reduced to one switch.

## 5. Stress (`stress_sweep`, 384 programs, 44.1 / 48 / 96 kHz)

Default: no panic, no NaN, no block size dependence, no allocator call on the audio path. The "without" run covers only the 168 programs the default run flagged for stuck, sustain, click or rate, so it cannot show defects that only it would have elsewhere.

| Check | Default | Without (same 168) | Cause |
|---|---:|---:|---|
| Stuck synth gates | 3 programs | 0 | **bug**: carried voices and an arpeggiator, bean `ns4-stv2` |
| Output still sounding after release | 6 | 0 | intended: the change target stores KB Hold (gone with `--legacy-program-kb-hold`, checked on all six) |
| Step at the program change | 146 | 127 | open since 12-27 (100 programs then); largest 0.76 (`Fat Wheel`) |
| Host rate rows | 23 | 13 | not attributed; `Glow Chords Whl` 12 dB in one band at -48 dBFS at 96 kHz, `Dance Lead` 3.9 dB level at 44.1 kHz |

### 5.1 Block time

One process, `--workers 3`, 64 frames, share of the block time at p99.9:

| Program | 48 kHz without / default | 96 kHz without / default |
|---|---|---|
| `Resonant Peaks` | 0.69 / 1.84 | 1.74 / 3.84 |
| `Helium Whl` | 1.27 / 1.75 | 1.55 / 3.10 |
| `Wind Section 1` | 0.40 / 1.31 | 0.90 / 2.60 |
| `Pearl Str Fl Whl` | 0.69 / 1.23 | 1.37 / 2.52 |
| `Glow Chords Whl` | 0.71 / 1.09 | 1.52 / 3.36 |

`--legacy-synth-voice-pool` halves it (`Resonant Peaks` 2.00 to 0.98, `Glow Chords Whl` 1.58 to 0.74): the shared 48 voice pool (D1599) is the main cost. Single runs on this VM move by about 30 %. Over 1.0 means dropouts on a host this slow; not measured on a desktop CPU.

## 6. D22 guard

| Number | State |
|---|---|
| 17 clip `synth_validate` mean | **not run**: the video and lesson clips are not on this host. Last recorded 3.99 on 12-26, against 3.78 on 12-24 ([d22-guard-video-clips](d22-guard-video-clips.md)) |
| 384 program sweep | section 2 |

## Implications

- One clear defect from the newer defaults: stuck gates after a program change to an arpeggiated layer (`ns4-stv2`).
- Three open questions against the LLE or the firmware: program change steps (`ns4-pcx7`), filter drive level (`ns4-fdr4`), Unison on `Short Chords` (`ns4-scu5`).
- No new silence, NaN or panic; fewer clamped frames and clicks than without the new defaults.
- CPU cost rose a lot, mostly from the 48 voice pool.

## Follow-ups

1. Fix `ns4-stv2`.
2. Rerun the 17 clip mean where the clips are.
3. Measure block time on a desktop CPU.
4. The hardware clips (owner).

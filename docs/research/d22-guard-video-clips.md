# D22 guard with the local video clips, and Windows CPU timing

- **Checked:** 2026-12-26, `main` at `4c90019cf`, OS v1.66, release builds (`cargo +1.100.0`), one Windows 11 machine (AMD Ryzen 9 5900XT, 32 logical processors), `NS4_WAVE_TABLES` set to the v1.66 update file.
- **Sources (local, never committed):** the Part A demo video, three lesson clips, the factory backup. `tools/synth_validate.py` (17 clips, variant `strip+st+tbl`, lesson clips with `ladder_rate=1 osc_pre_filter=1 env_ladder=1 settled=1`), `tools/emu_vs_hw.py --confirmed-only` (11 organ, piano and FX segments of the same video), `optin_sweep` (384 programs). Numbers: [d22-guard-video-clips.json](data/d22-guard-video-clips.json).
- **Question:** which of the default flips that wait on D22 pass the clip guard on current `main`?

Score is the mean absolute band delta against the hardware clip in dB; lower is better. The bar: mean not worse, no clip worse by more than 0.3 in score ([guard-17-states](guard-17-states.md)) or by more than 3 dB in presence or RMS ([synth-validation](synth-validation.md)). All numbers are EMPIRICAL. No constant was tuned and no default was changed.

## 1. The baseline got worse after 2026-12-24

The 17-clip mean of the default is **3.99**, against 3.78 on 2026-12-24. A build of the 12-24 commit (`bb314461`) gives the recorded scores on today's inputs, so the change is in the code. Bisected on the first parent line:

| Clip | `bb314461` | `main` | Cause | With the opt-out |
|---|---:|---:|---|---:|
| `sine_pluck` | 8.54 | 12.18 (presence -28.9 to -35.6 dB) | pull request 1599, shared 48 voice pool by default ([D1599](../decisions/D1599-synth-voice-pool-on-by-default.md)) | 8.45 (`--legacy-synth-voice-pool`) |
| `horizon_whl` | 1.47 | 1.82 | 1.47 to 1.59 over earlier commits (not traced), then pull request 1668, arpeggiator step law by default ([D1668](../decisions/D1668-arp-step-law-default.md)) | 1.59 (`--legacy-synth-arp-step-law`) |

- Both clips are over the 0.3 score bar, and `sine_pluck` is over the 3 dB presence bar. Both flips merged without a clip run.
- Both laws are read from the firmware (the pool size and steal order, a new voice on each strike; the arpeggiator step selector). Why the two clips prefer the older behaviour is **not traced**. Neither law was compared with a hardware recording.

## 2. Verdicts

"No signal" means no clip or segment changes, so the guard cannot pass or fail the switch.

| Flip | 17 clips, mean | 17 clips changed | Demo segments | 384 programs changed (over 0.5 dB, max dB RMS) | Verdict |
|---|---|---:|---|---|---|
| Firmware cutoff `--synth-fw-cutoff` | 3.99 to **5.08** | 12 | pipe 1.67 to 1.28, grand pad 1.39 to 1.48 | 203 (67, 14.4) | **fails** |
| Sample pitch `--sample-pitch fw` | 3.99 | 0 | with loop: `B3 Old Forest` 2.93 to 3.14, others within 0.01 | 110 (22, 5.2) | within the bar, almost no signal |
| Sample loop `--sample-loop-fw` | 3.99 | 0 | measured only with pitch | 39 (0, 0.03) | within the bar, almost no signal |
| B3 processor and scanner | 3.99 | 0 | B3 chords 4.42 to **7.79**, `B3 Old Forest` 2.93 to **4.82** | 20 (13, 3.3) | **fails** |
| B3 processor, scanner, firmware Leslie | 3.99 | 0 | B3 chords 4.42 to **5.43** (RMS -9.1 to -14.4 dB), `B3 Old Forest` 2.93 to **4.82** | 20 (15, 13.4) | **fails** |
| Reverb SHARC bounds `--fx-reverb-sharc-bounds` | 3.99 | 0 | none | **0** | has no effect under the default |
| Sustain hold `--firmware-sustain-hold` | 3.99 | 0 | none | see section 4 | no signal |
| Re-strike `--firmware-synth-restrike` | 3.99 | 0 | none over 0.01 | see section 4 | no signal |
| Piano release time | 3.99 | 0 | piano scores within -0.04 to +0.02 | 98 (0, 0.18) | within the bar |
| Piano shaped release, Soft Release | 3.99 | 0 | none | 62 (0, 0.26) and 5 (0, 0.22) | no signal |
| WAVE bank (D127), compared with `--no-synth-wave-bank` | 3.99 | 0 | none | 12 (7, 7.3) | no signal |

No sweep has a NaN, a panic or new silence. One program newly clips with the WAVE bank removed.

## 3. The ones that get worse

**Firmware cutoff.** Clips over the bar: `pad_silk` 1.44 to 6.99, `mega_line` 3.22 to 5.97, `sine_pluck` 12.18 to 14.47, `ag_zap_saw` 9.30 to 16.24, `sci_fi_80s` 1.65 to 2.22, `lead_smooth` 0.93 to 1.69. The explanation in [synth-fw-cutoff-clips](synth-fw-cutoff-clips.md) still applies: against the LLE the switch is closer (median colour gap 5.0 to 3.4 dB), the default's cutoff factors were fitted on these clips, the replay velocity is assumed, and on the laser zap the LLE itself is brighter than the recording.

**B3 path.** Against the LLE ([organ-census-2026-12-26](organ-census-2026-12-26.md), dry, one note, firmware path with Leslie):

| Program | LLE colour gap, default to firmware path | LLE level gap | Clip direction |
|---|---|---|---|
| `B3 Old Forest` (rotary off) | 2.2 to 2.9 dB | -2.2 to -2.5 dB | worse: agrees with the LLE |
| `B3 Chords n Solo` | 6.8 to 4.5 dB | -1.6 to +1.0 dB | worse: **not explained** |

For `B3 Chords n Solo` the LLE check does not cover what the clip has: effects on, the whole phrase, and drawbar positions taken from the stored program (assumed for the video). The Leslie drive level is an open item of the census. The processor and scanner without the firmware Leslie has no LLE number, so its 7.79 is not explained either.

**Reverb bounds.** Under the default ring words no access leaves the delay line ([fx-rvbmulti-bounds](fx-rvbmulti-bounds.md)), so the signed and unsigned rules give the same words: 0 of 384 programs differ. With `--legacy-reverb-ring-words` the switch changes 317, at most 0.09 dB RMS. The D1243 flip decides nothing while the ring words stay default.

## 4. Pedal switches over the 384 programs

The clips and `optin_sweep` send no pedal, so these were run with `ns4 render-patch` (notes 48, 55, 64, 72, struck at 0 s and 0.5 s, held 0.25 s each, 2 s render).

| Pedal | Sustain hold: changed (over 0.5 / over 3 dB, max) | Re-strike: changed (over 0.5 / over 3 dB, max) |
|---|---|---|
| Sustain 127 | 0 | 106 (75 / 10, 4.4 dB) |
| Half pedal 64 | 272 (239 / 175, 22.4 dB) | 79 (3 / 0, 0.7 dB) |
| Sostenuto | 272 (242 / 177, 22.2 dB) | 79 (3 / 0, 0.7 dB) |

The hold switch is large by design: without it the half pedal and sostenuto do not hold organ or synth notes. The firmware rule is VERIFIED on the ARM ([synth-sustped](synth-sustped.md)); no clip judges it.

## 5. CPU timing on Windows

`ns4 bench`, 2000 blocks of 128 frames at 48 kHz (deadline 2.667 ms), median of 5 interleaved runs, plain release build (no PGO). Other programs kept the machine at 25 to 55 % load. `auto` is 3 FX workers. The output hash of each scenario is the same with 0 and 3 workers, paced or not.

Mean / p99 in ms:

| Scenario | 0 workers, unpaced | 0 workers, paced | auto, unpaced | auto, paced |
|---|---|---|---|---|
| `worst` | 3.05 / 3.95 (79 % late) | 3.18 / 3.93 (89 % late) | 1.01 / 1.30 | 1.09 / 1.37 |
| `typical` | 0.97 / 1.26 | 1.03 / 1.41 | 0.46 / 0.67 | 0.50 / 0.69 |
| `organ-bass-off` | 1.12 / 1.44 | 1.19 / 1.58 | 0.47 / 0.71 | 0.52 / 0.72 |
| `organ-bass-fast` | 1.23 / 1.65 | 1.25 / 1.68 | 0.50 / 0.80 | 0.55 / 0.80 |
| `organ-bass` (exact) | 1.63 / 2.13 | 1.71 / 2.23 | 0.84 / 1.31 | 0.89 / 1.30 |

| Question | Result |
|---|---|
| Bean `c882`: worst case mean under 1.6 ms and p99 under 2.6 ms | met with workers (1.09 / 1.37 ms paced); not met on one thread |
| PRD 0.8 ms mean | typical and Bass fast met with workers; worst and Bass exact not met |
| Organ Bass in real time | yes, both modes, with or without workers (at most 0.1 % late blocks) |
| Stage alone (`organ_fw_bench`, s of CPU per s of audio) | Bass exact 0.25, Bass fast 0.10, B3 0.25, B3 fast 0.10, Farfisa 0.10 |
| Editor frame, CPU side, 2x (`frame_cost` test, 5 runs) | 1.8 to 2.1 ms, under the 4 ms budget; GPU time not measured |

## 6. Plugin validator

| Format | Result |
|---|---|
| CLAP, `clap-validator` 0.4.1 | 44 run: 30 passed, 4 failed, 1 warning (scan time 107 ms), 9 skipped. The failures are the four upstream ones of [HOST_COMPATIBILITY](../HOST_COMPATIBILITY.md) 7.4 (`state-invalid-random` crash, three `state-reproducibility-*`) |
| VST3 | **not run**: no `pluginval` or VST3 `validator` found on the machine |

No DAW was used.

## Implications

- No flip of this list should become default on the strength of this run alone. Cutoff and the B3 path fail; the others pass only where the clips barely or never reach them.
- Two flips already on `main` (voice pool, arpeggiator step law) fail the bar on one clip each. The owner decides whether that stands.
- The 17 clips are synth programs. They say nothing about organ, piano release, pedals or the WAVE bank.

## Follow-ups

- Trace why `sine_pluck` loses 6.7 dB of presence under the shared voice pool (compare the voice list with the LLE on `Sine-Saw Plk Whl`).
- An LLE render of the `B3 Chords n Solo` phrase with effects on, default against the firmware path.
- A hardware clip with a pedal, one of a WAVE program, and one of a sample program.
- Rerun the guard on a later `main`: it has moved past `4c90019cf`, including Leslie changes and the stage Unison default (D1666), so those numbers are for `4c90019cf` only.

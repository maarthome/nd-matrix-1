# Absolute level, reverb tail and filter gap: what the firmware answers

- **Checked:** 2026-12-26, `main` at `4c90019c`; the organ run was repeated at `0fefef30` (every row within 0.03 dB).
- **Sources (local, never committed):** OS v1.66 update file (also `NS4_WAVE_TABLES`), its DSP and ARM images, the factory bank `Nord Stage 4 Factory Restore RevK v1.66.ns4b`, `lle_census_native`, `lle_engine_run` with `NS4_LLE_FX_FW_RATE=1 NS4_LLE_FX_FIR=1 NS4_LLE_FIR_ACCEL=1`. No hardware recording was opened or downloaded. Data (numbers and program names only, D20, D128): [organ](data/level-tail-filter-organ.csv), [Grand Pad](data/level-tail-filter-pad.csv), [synth filters](data/level-tail-filter-synth.csv).
- **Question:** can the absolute level (OQ24, OQ86), the reverb tail (OQ21b) and the filters be taken from the firmware instead of a real keyboard?

Every number is **EMPIRICAL**: one deterministic run against the LLE. The LLE is not the instrument. Levels are in DAC terms (LLE host WAV + 6.02 dB).

## 1. Short answer

| Item | From the firmware? | State |
|---|---|---|
| Organ gain `K` (OQ24) | Yes. The firmware applies no `K` | Already the default since [D1486](../decisions/D1486-piano-and-organ-level-as-the-firmware-sets-them.md). Vox within 0.05 dB and Pipe within 0.75 dB of the LLE. `K` survives only behind `--legacy-organ-level` |
| Level past the DAC word (OQ86) | No | The analog output stage is not in the OS file |
| Synth level | Should be, not matched yet | Native is 4.4 dB (median, 114 programs) above the LLE, and the filter is not the cause (section 4) |
| Reverb tail (OQ21b) | Yes | The "13.4 s against 6.7 s" gap is not a reverb measure. Against the LLE the native tail is now **twice too long** (section 3). Porting work |
| Filters | Mostly | Ports that already exist take 101 programs over a limit to 60; only 8 of the 60 depend on the filter (section 4) |

## 2. Organ level (OQ24)

The 27 factory programs of [organ-census-2026-12-26](organ-census-2026-12-26.md), organ layers only, effects off, note 60, velocity 100, held RMS 87.5 to 237.5 ms after the onset. Native minus LLE, dB:

| Model | Programs | Default (firmware chain) median, range | `--legacy-organ-level` median, range |
|---|---:|---|---|
| Vox | 2 | -0.04, -0.05 to -0.02 | +6.8 |
| Pipe1 / Pipe2 | 4 | -0.71, -0.74 to -0.53 | +10.5 |
| B3 | 20 | -2.4, -10.8 to +4.2 | +4.9, -3.6 to +11.2 |
| Farfisa | 1 | +7.9 | +7.9 (no level law on this path) |

- The chain words are `1.6 x 1.3 x 0.3732 = 0.776` (ARM layer sender to PNO core 1, then the FX output path), [organ-output-law](organ-output-law.md), D189. None of them is fitted. The LLE lands on the same level with no extra factor, so there is no place left where the firmware would apply `K`. This agrees with [D315](../decisions/D315-the-organ-level-k-is-not-a-firmware-word-for-any-measured.md).
- No render changes in this PR: the replacement OQ24 asked for is already the default, with its opt-out.
- The B3 spread is the rotary and percussion path, not the level law: the Vox and Pipe rows run the same chain words. [organ-census-2026-12-26](organ-census-2026-12-26.md) s2 has B3 at 0.9 dB median on the opt-in firmware path.
- Farfisa has its own opt-in stage ([D1578](../decisions/D1578-the-farfisa-stage-takes-the-program-registration.md)), not run here.
- OQ24's second half (the pedal position of one video) is a fact about a recording. The default no longer depends on that video.
- The hardware clips stay about 11 dB above the chain law (D1486). Their recording gain is unknown, so the clips cannot separate it from the analog stage.

## 3. Reverb tail (OQ21b)

Factory program `Grand Pad`, notes 48 and 60, velocity 64, on at 62.5 ms, off at 1.0 s, 8 s render. `T60` is a line fit of 50 ms windows from 0.3 to 5 s after the release, down to -60 dB.

| Render | LLE, firmware FX rate | Native |
|---|---:|---:|
| Both layers, pedal up | 4.6 s | 8.4 s |
| Synth layer alone (Hall) | 4.9 s | 8.6 s |
| Piano layer alone | 1.9 s | 4.1 s |
| Effects off | 1.0 s | 1.0 s |

With the sustain pedal down the level falls less than 10 dB by 7 s in both engines: that decay is the voices (amp decay 45 s), not the reverb. The hardware 13.4 s was read from releases in a pedalled video and could not resolve a tail (quartiles spread over 21 s, [bank-v146-video](bank-v146-video.md) s5). The video note stream is not in the repository, so that segment was not re-rendered.

**Source of the difference: the reverb call rate.**

| Run | Synth alone | Piano alone |
|---|---:|---:|
| LLE, firmware FX rate (`NS4_LLE_FX_FW_RATE=1`) | 4.9 s | 1.9 s |
| LLE, default rate (one FX pass per two tone passes) | 9.4 s | 4.2 s |
| Native | 8.6 s | 4.1 s |

- `--wwatch fx1:0xC1AE8:0x100` on the synth render: between tick 10,000 and 14,000 the store at `pc 0x120D97` of the reverb core runs 14,468 times at the firmware rate and 7,236 at the default rate (ratio 2.00).
- The native port runs the routine once per 4 frames at `F = 43,402 Hz` ([D410](../decisions/D410-the-firmware-reverb-is-the-core-default-it-runs-at-the-dsp.md)), 10,850 calls a second. The firmware makes one stage call per DSP pass, 21,701 a second, and a synth unit gets 4 frames per pass at `2F` ([fx-unit-rates](fx-unit-rates.md), which left the reverb cadence unchecked).
- Piano buses run the 2-frame routine `0x1211C1` ([lle-program-reverb](lle-program-reverb.md) s1), which is not ported; the native core plays them through the 4-frame routine.
- The earlier "port within 0.5 dB of the LLE" ([reverb-lle-double](reverb-lle-double.md)) is consistent with this: the default-rate LLE still matches the port.

**Not ported here.** It changes every program with a reverb. The synth side needs the routine at `2F` behind a rate match (how the host frames are doubled is a design choice), the piano side needs `0x1211C1`. Not proven on a chip: that the reverb stage is dispatched once per pass comes from the firmware running in the LLE.

Width, same renders: the synth layer alone, effects off, has side over mid 0.56 in the LLE and 0.00 native. That is the Stage unison default (open pull request 1666), not the reverb.

## 4. Filters

114 of the 116 synth-only factory programs (two names did not map to a backup entry), effects off, note 60. A program is over a limit when its level is more than 3 dB from the default median, or its third-octave colour is over 4 dB ([native-vs-lle-full-sound](native-vs-lle-full-sound.md) limits).

| Native variant | Over a limit | Median abs level dB | Median colour dB |
|---|---:|---:|---:|
| Default | 101 | 4.0 | 5.7 |
| `--synth-filter-drive --synth-stage3` | 97 | 3.7 | 5.2 |
| The two above and `--synth-fw-cutoff` | 81 | 3.3 | 3.8 |
| `--synth-fw-fm --synth-filter-drive --synth-lfo-unipolar --synth-stage3` (open pull request 1595) | 90 | 3.2 | 4.6 |
| Those four, `--synth-fw-cutoff` and `--synth-unison-sync` | 60 | 2.1 | 3.0 |
| Default, filter removed on both sides (`--ablate filter`) | 75 | 3.5 | 3.4 |
| All six, filter removed on both sides | 63 | 2.1 | 3.0 |

What is left:

| Gap | Porting work? |
|---|---|
| Drive stage, LP+HP (raw type 3) stage | Ported, off. Open pull request 1595 turns them on |
| Cutoff path (`--synth-fw-cutoff`) | Ported, off. A decision, not porting: it fails the hardware clip guard ([D1296](../decisions/D1296-synth-firmware-cutoff-path-opt-in.md)) and D1595 keeps it off. It is the largest single filter step (16 programs on top of Drive and LP+HP) |
| 52 of the 60 programs left with all six switches | Not the filter: still over with the filter removed (oscillator rows, arpeggiator and LFO, unison, level; [synth-census-1224-causes](synth-census-1224-causes.md)) |
| 8 of the 60: `Filter Bank Ld`, `Chrome Layer`, `Favorite Video`, `Daft Lead`, `Lyle Lead J3`, `Vintage OB Pad`, `Winter Breeze Db`, `Super Org Punch` | Within limits once the filter is removed. Candidates for real filter work; cause not traced |
| Median level +4.4 dB | Not the filter (same with it removed). Not traced |

## 5. Reproduce

Build the image directory as in [native-vs-lle-full-sound](native-vs-lle-full-sound.md) s6 (`DIR`), with `boot_log.jsonl` from `arm_bulk_tables.py capture` in `DIR`.

```bash
cargo build --release -p nord-tools --bin lle_census_native --bin lle_engine_run --bin lle_layer_solo
export NS4_LLE_FX_FW_RATE=1 NS4_LLE_FX_FIR=1 NS4_LLE_FIR_ACCEL=1 NS4_WAVE_TABLES=UPDATE.exe
# organ (--organ-only) and synth (--only-file LIST) native renders; add switches with --tag -NAME
target/release/lle_census_native BK.ns4b W --ticks 14000 --only-file LIST \
  --event 1500:on:60:100 --event 9500:off:60
# Grand Pad parts
target/release/lle_layer_solo BK.ns4b "Program/Bank A/Grand Pad.ns4p" W --ticks 192000 \
  --event 1500:on:48:64 --event 1500:on:60:64 --event 24000:off:48 --event 24000:off:60
```

The oracle side is `lle_full_census.run_oracle(W, DIR, exe, row, variant, script=...)` for each row of `W/index.jsonl`, with `lle_full_census.TICKS` set to the tick count. Metrics are `lle_census_audio.compare`.

## Implications

- No hardware recording is needed for the organ level law, the reverb time base or the ported filter stages: the LLE settles them.
- A recording is still needed for the analog output level and to judge any of this against the instrument.

## Follow-ups

1. Port the reverb call rate (synth at `2F`, piano `0x1211C1`) behind a switch, with sweep numbers.
2. Trace the 4.4 dB synth level.
3. Attribute the 8 filter programs.
4. When pull request 1673 has landed, drop OQ24 from [OPEN-QUESTIONS](../OPEN-QUESTIONS.md) and rewrite OQ21b around follow-up 1.

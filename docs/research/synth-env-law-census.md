# `--synth-fw-env-law` against the LLE in full sound: why some programs get worse

- **Checked:** 2026-12-23. Oracle renders and all native variants at `5382db32` or later (after D1302, PR 1296, #1317).
- **Correction:** the first version of this note (merged with PR 1326) was measured on an oracle whose firmware routing added images at `10,850.6 Hz +- f` to synth and sample voices (fixed by #1317, [sample-deemphasis](sample-deemphasis.md)). Its census numbers are withdrawn; every number below is re-measured. The verdict did not change. The ORG core 2 trace of section 3 does not use that routing.
- **Sources (local, never committed):** factory bank v1.66, OS v1.66 images built as in [native-vs-lle-full-sound](native-vs-lle-full-sound.md) s6; `lle_full_census.py` harness, wet renders only, one note (60, velocity 100, held 0.33 s); `tools/synth_env_trace.py` on ORG core 2 (`sharc-sys`). Data (numbers and program names only, D20, D128): [synth-env-law-census.csv](data/synth-env-law-census.csv), [synth-env-law-census-cutoff.csv](data/synth-env-law-census-cutoff.csv).
- **Question:** the census switch sweep (PR 1306) showed `--synth-fw-env-law` with the best balance but some programs worse. Is the port wrong, and can the switch be the default?

Every score here is **EMPIRICAL**: one deterministic run against the LLE, which is not the instrument.

## 1. Method

`excess` is the summed excess of level, colour, tail and width over the census limits (3 / 4 / 10 / 10 dB, ASSUMED). A program is better or worse when `excess` moves by more than 0.1 and a gap moved by at least 0.3 dB. The oracle was rendered for the 173 programs whose native render the switch changed before D1302; 172 sound on both sides. Programs the switch does not change were not rendered, and neither were programs that only the ADR or settled-rate switches change.

## 2. Result

| Variant (against the default) | moved | better | worse | total excess | median colour gap dB |
|---|---:|---:|---:|---:|---:|
| default | | | | 495.1 | 7.91 |
| `--synth-fw-env-law` | 91 | 41 | 32 | 485.6 | 7.65 |
| `--synth-filter-law 1.0` (fitted cutoff factors off) | 139 | 50 | 65 | 493.3 | 7.55 |
| env law + filter law | 141 | 67 | 38 | 455.0 | 6.36 |
| env law + `--synth-stage3` | 103 | 54 | 29 | 459.6 | 7.27 |
| env law + filter law + stage 3 | 146 | 83 | 30 | 417.7 | 6.32 |
| `--synth-fw-cutoff` (PR 1296: env law, knob word corner, factors off) | 152 | 86 | 35 | 440.3 | 6.14 |
| `--synth-fw-cutoff` + stage 3 | 154 | 99 | 28 | 404.7 | 5.88 |
| `--synth-fw-adr-law` | 152 | 42 | 52 | 500.5 | 7.71 |
| `--synth-settled-rates` | 139 | 34 | 23 | 489.6 | 7.58 |

The level offset of the oracle buffer is unknown (10.55 dB used). At 8.55 and 12.55 dB the default, env law and firmware cutoff rows keep the same order by total excess.

The first census sweep (PR 1306, on an older `main`) reported a 56 program sample: 17 moved, 10 better, 2 worse (`Bounce Clav`, `Oo Pad Whl`). 54 of those entries are in this index and give 17 moved, 10 better and 4 worse: the same two, plus `PWM and Noise` and `5th Poly Arp` by less than 0.25.

## 3. The port is not the cause

Cutoff index in semitones, layer A, oracle tap against `synth_env_native`:

| Program | oracle peak | env law | default |
|---|---:|---:|---:|
| `Smooth Lead` | 88.00 | 88.00 | 80.43 |
| `Shimmer Upright` | 115.00 | 115.02 | 99.40 |

`Sidechain String` layer A has envelope amount 0, so the law cannot move it; its change is in layers B and C. `ScissorSplit Whl` layer A is Ladder24 and its trace was inconclusive (the oracle reads index 87 before the key on a knob of 23); it is not evidence either way.

## 4. What makes programs worse

The default strip path multiplies the cutoff by row and filter type factors (`p_table.rs`, `p_type.rs`, EMPIRICAL, fitted on clips while the sweep was 31 semitones short). The firmware has no such factor ([synth-env-level-link](synth-env-level-link.md)). The env law adds the missing semitones and the factors stay on top. A second stand-in matters on raw filter type 3, which plays LP12 by default.

| Program | default | env law | env law + filter law | + stage 3 | `--synth-fw-cutoff` |
|---|---:|---:|---:|---:|---:|
| `ScissorSplit Whl` | 8.18 | 12.01 | 2.27 | 2.27 | 2.27 |
| `Sidechain String` | 3.50 | 5.48 | 3.88 | 0.83 | 3.90 |
| `Shimmer Upright` | 3.73 | 4.72 | 0.09 | 0.09 | 0.16 |
| `Smooth Lead` | 0.49 | 1.21 | 0.00 | 0.00 | 0.00 |
| `Bounce Clav` | 4.92 | 5.55 | 3.59 | 3.59 | 3.59 |
| `Oo Pad Whl` | 0.51 | 0.81 | 0.31 | 0.00 | 0.31 |

Of the 32 programs the env law makes worse, 24 are back at or under the default with the factors off (25 with stage 3 too), and 23 with `--synth-fw-cutoff` (24 with stage 3). The rest are not explained.

No port change is made: removing the factors under the env law is the cutoff path of PR 1296 (`--synth-fw-cutoff`, on `main`, opt-in). It failed the D22 guard (17 clip mean 3.50 to 4.20), and the cause of that gap is not explained.

## 5. ADR law and settled rates

Both change envelope timing and sustain, and cancel out on this short note:

| Switch | Largest gains (excess) | Largest losses |
|---|---|---|
| `--synth-fw-adr-law` | `Wooden Queen` 4.39 (level gap -18 to -5 dB, the 0.5 filter floor), `16th Note Bass` 2.02, `Swell Saws` 1.19 | `PineScape Synth` 1.85 (colour 8 to 16 dB), `Replica Lead` 1.61, `Shimmer Upright` 1.22 |
| `--synth-settled-rates` | `Swell Saws` 1.19, `16th Note Bass` 1.04, `Circus Box` 0.79 | `Replica Lead` 1.12, `Shimmer Upright` 0.77, `Hangar Choir` 0.55 |

A 0.33 s hold says little about decay rates, so neither result argues for or against the firmware tables, which stay VERIFIED on their own ([synth-env-rates-settled](synth-env-rates-settled.md)).

## 6. Rerun

```bash
uv run python tools/lle_full_census.py run --work W --lle-dir DIR --backup BK.ns4b --jobs 4
# per variant, same note: target/release/lle_census_native BK.ns4b W/var/E --ticks 14000 --no-dry \
#   --event 1500:on:60:100 --event 9500:off:60 --synth-fw-env-law   (W/var/E/sounds -> W/sounds)
uv run python tools/synth_env_law_census.py --work W --base D=W --variant E=W/var/E \
  --programs list.txt --out docs/research/data/synth-env-law-census.csv
```

`lle_census_native` can exceed 14 GB on a full bank; run it in chunks with `--only-file`.

## What a default flip would need

1. A D22 score of `--synth-fw-cutoff --synth-stage3` against the default on the 17 clips. The clips are only on the owner's machine; without them nothing is flipped.
2. An explanation of why the clips score `--synth-fw-cutoff` worse while the LLE scores it better.
3. An opt-out switch, a decision record citing the owner's approval, and before and after renders.

## Implications

- `--synth-fw-env-law` is **not** a default candidate on its own: it removes 2 % of the excess, makes 32 programs worse, and failed the D22 clips before (D223).
- The candidate is `--synth-fw-cutoff` with `--synth-stage3`: it removes 18 % here (11 % without stage 3). The D22 clips disagree with the LLE, so that has to be settled first.

## Follow-ups

- Score `--synth-fw-cutoff` with `--synth-stage3` on the D22 clips (owner's machine).
- The programs still worse with the factors off (s4).
- A census note held for seconds, to score the ADR switches.

# `--synth-fw-env-law` against the LLE in full sound: why some programs get worse

- **Checked:** 2026-12-23. Native renders at `58537920` (after D1302); the default, env law and `--synth-fw-cutoff` rows again after merging `70a5b62f` (same default and env law totals). Oracle renders with `lle_engine_run` built at `a21aee5f`, OS v1.66.
- **Sources (local, never committed):** factory bank v1.66, OS v1.66 images built as in [native-vs-lle-full-sound](native-vs-lle-full-sound.md) s6; `lle_full_census.py` harness, wet renders only, one note (60, velocity 100, held 0.33 s); `tools/synth_env_trace.py` on ORG core 2 (`sharc-sys`). Data (numbers and program names only, D20, D128): [synth-env-law-census.csv](data/synth-env-law-census.csv), [synth-env-law-census-cutoff.csv](data/synth-env-law-census-cutoff.csv).
- **Question:** the census switch sweep (PR 1306) showed `--synth-fw-env-law` with the best balance but some programs worse. Is the port wrong, and can the switch be the default?

Every score here is **EMPIRICAL**: one deterministic run against the LLE, which is not the instrument.

## 1. Method

`excess` is the summed excess of level, colour, tail and width over the census limits (3 / 4 / 10 / 10 dB, ASSUMED). A program is better or worse when `excess` moves by more than 0.1 and a gap moved by at least 0.3 dB. The oracle was rendered for the 173 programs whose native render the switch changed before D1302; 172 sound on both sides. Programs the switch does not change were not rendered, and neither were programs that only the ADR or settled-rate switches change.

## 2. Result

| Variant (against the default) | moved | better | worse | total excess | median colour gap dB |
|---|---:|---:|---:|---:|---:|
| default | | | | 587.5 | 10.98 |
| `--synth-fw-env-law` | 92 | 39 | 30 | 575.3 | 10.67 |
| `--synth-filter-law 1.0` (fitted cutoff factors off) | 136 | 43 | 67 | 593.4 | 11.39 |
| env law + filter law | 140 | 66 | 46 | 554.4 | 10.07 |
| env law + `--synth-stage3` | 103 | 53 | 26 | 547.9 | 9.83 |
| env law + filter law + stage 3 | 145 | 84 | 34 | 514.1 | 9.36 |
| `--synth-fw-cutoff` (PR 1296: env law, knob word corner, factors off) | 155 | 86 | 44 | 540.1 | 9.95 |
| `--synth-fw-cutoff` + stage 3 | 157 | 99 | 33 | 501.8 | 9.20 |
| `--synth-fw-adr-law` | 150 | 42 | 53 | 594.1 | 11.02 |
| `--synth-settled-rates` | 138 | 35 | 19 | 581.7 | 10.81 |

The level offset of the oracle buffer is unknown (10.55 dB used). At 8.55 and 12.55 dB the order of the env law rows by total excess does not change.

The PR 1306 subset (17 of 56 programs, 10 better, 2 worse) was on an older `main` and its program list was not committed, so it is not reproduced exactly. In the first 56 programs of the index the worse ones here are `Shimmer Upright`, `Smooth Lead`, `Horizon Whl`, `Oo Pad Whl`, `Believer` and `12dB Sweep`.

## 3. The port is not the cause

Cutoff index in semitones, layer A, oracle tap against `synth_env_native`:

| Program | oracle peak | env law | default |
|---|---:|---:|---:|
| `Smooth Lead` | 88.00 | 88.00 | 80.43 |
| `Shimmer Upright` | 115.00 | 115.02 | 99.40 |

`Sidechain String` layer A has envelope amount 0, so the law cannot move it; its change is in layers B and C. `ScissorSplit Whl` layer A is Ladder24 and its trace was inconclusive (the oracle reads index 87 before the key on a knob of 23); it is not evidence either way.

## 4. What makes programs worse

The default strip path multiplies the cutoff by row and filter type factors (`p_table.rs`, `p_type.rs`, EMPIRICAL, fitted on clips while the sweep was 31 semitones short). The firmware has no such factor ([synth-env-level-link](synth-env-level-link.md)). The env law adds the missing semitones and the factors stay on top. A second stand-in matters on raw filter type 3, which plays LP12 by default.

| Program | default | env law | env law + filter law | + stage 3 |
|---|---:|---:|---:|---:|
| `ScissorSplit Whl` | 7.86 | 11.10 | 3.22 | 3.22 |
| `Sidechain String` | 3.73 | 5.69 | 4.10 | 0.95 |
| `Shimmer Upright` | 4.85 | 5.56 | 1.87 | 1.87 |
| `Smooth Lead` | 1.63 | 2.08 | 1.18 | 1.18 |

Of the 30 programs the env law makes worse, 21 are back at or under the default with the factors off, and 23 with stage 3 too. The rest are not explained.

No port change is made: removing the factors under the env law is the cutoff path of PR 1296 (`--synth-fw-cutoff`, now on `main`, opt-in). On this census it gives `ScissorSplit Whl` 3.22, `Sidechain String` 4.11 (0.94 with stage 3), `Shimmer Upright` 1.84, `Smooth Lead` 1.18; of the 30 programs, 21 are at or under the default with it and 23 with stage 3. It failed the D22 guard (17 clip mean 3.50 to 4.20), and the cause of that gap is not explained.

## 5. ADR law and settled rates

Both change envelope timing and sustain, and cancel out on this short note:

| Switch | Largest gains (excess) | Largest losses |
|---|---|---|
| `--synth-fw-adr-law` | `Wooden Queen` 4.30 (level gap -18 to -5 dB, the 0.5 filter floor), `16th Note Bass` 2.02 | `PineScape Synth` 1.86 (colour 8 to 16 dB), `Replica Lead` 1.62, `Steam Piano` 1.08 |
| `--synth-settled-rates` | `16th Note Bass` 1.04, `Circus Box` 0.94, `Swell Saws` 0.92 | `Replica Lead` 1.13, `Shimmer Upright` 0.74, `Hangar Choir` 0.55 |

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

## Implications

- `--synth-fw-env-law` is **not** a default candidate on its own: it removes 2 % of the excess, makes 30 programs worse, and failed the D22 clips before (D223).
- The candidate is `--synth-fw-cutoff` with `--synth-stage3`: it removes 15 % here. The D22 clips disagree with the LLE, so that has to be settled first.

## Follow-ups

- Score `--synth-fw-cutoff` with `--synth-stage3` on the D22 clips (owner's machine).
- The programs still worse with the factors off (s4).
- A census note held for seconds, to score the ADR switches.

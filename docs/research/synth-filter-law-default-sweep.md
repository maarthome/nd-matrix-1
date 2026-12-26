# Cutoff factor 1.0 and the 127 semitone envelope on by default: factory sweep

- **Checked:** 2026-12-26, OS v1.66, release builds, Linux x86_64, `NS4_WAVE_TABLES` unset.
- **Sources (local, never committed):** factory backup v1.66, `program_sweep` of `main` at `3332c278` (before) and of pull request 1743 (after), the chip images and `lle_engine_run`. Data (numbers and program names only, D20, D128): [synth-filter-law-default-sweep.csv](data/synth-filter-law-default-sweep.csv), [synth-law-default-census.csv](data/synth-law-default-census.csv).
- **Question:** what do the two switches of [D1743](../decisions/D1743-chip-cutoff-factor-and-envelope-depth-default.md) move on the factory programs, do the opt-outs restore `main`, and are they closer to the LLE? All numbers are EMPIRICAL (one deterministic run).

## 1. Health, 384 programs, default mode

| Check | Before | After |
|---|---:|---:|
| NaN or Inf, silent programs | 0 | 0 |
| Programs with clipped samples | 8 | 6 |
| Programs with clamped frames | 8 | 8 |

Firmware mode: clipped 12 to 10, clamped 15 to 15. With `--legacy-synth-filter-law --legacy-synth-fw-env-law` all 384 render the statistics of `main`.

## 2. Level

201 programs change; 65 move 0.5 dB or more (40 up, 25 down), 6 by 3 dB or more, 2 by 6 dB or more. Firmware mode: 201, 63, 6, 2.

| Program | Change dB |
|---|---:|
| Unclocked Pad | -14.4 |
| Short Chords | +9.6 |
| PineScape Synth | -5.0 |
| Daft Lead | +4.9 |
| Mirror Image Pad | -4.8 |
| Oo Pad Whl | +3.1 |

Unclocked Pad was not compared with the LLE (it is not a synth-only program).

## 3. Against the LLE, synth-only programs

The wet census of [synth-filter-law-env-census-w18](synth-filter-law-env-census-w18.md), here on `main` defaults (without the pull request 1595 switches). `excess` is the summed amount over the census limits (limits ASSUMED).

| Against the pair | Programs that change | Excess, pair on | Excess without | Median abs colour, pair on / without |
|---|---:|---:|---:|---|
| Both off (before) | 94 | 187.3 | 229.9 | 4.95 / 6.0 |
| Factor off | 86 | 174.8 | 211.9 | 5.1 / 7.0 |
| Envelope law off | 62 | 112.2 | 133.9 | 5.25 / 7.2 |

The sums are over the programs each variant changes. With the pair, 46 programs are closer than before and 22 further away. The largest losses: Mirror Image Pad (2.4), Big Synth Whl (0.9), Super Org Punch (0.7). The largest gains: Glow Chords Whl (6.7), ScissorSplit Whl (6.3), Short Chords (3.3), Silk Pad (2.4).

## Implications

- The pair is closer to the LLE and worse on the 17 clips (4.611 against 3.948, [pc-bean-items](pc-bean-items.md) s1). D1743 is proposed until the owner merges it.

## Follow-ups

- Mirror Image Pad gets further from the LLE; not traced.
- Trace Unclocked Pad's level against the LLE.
- Find why six LP12 / LP24 clips prefer the fitted factors.

## Reproduce

```bash
cargo build --release -p nord-tools --bin program_sweep --bin lle_census_native
target/release/program_sweep BK            # per branch; --skip / --limit 24 to stay in memory
uv run python tools/synth_filter_variants.py --work W --backup BK \
    --out docs/research/data/synth-law-default-census.csv
```

# Synth programs far under the LLE: LFO range, LFO start phase and the raw type 3 stage

- **Checked:** 2026-12-26, `main` at `aae1aef4`, OS v1.66.
- **Sources (local, never committed):** chip images, factory backup `Nord Stage 4 Factory Restore RevK v1.66.ns4b` (public downloads, `AGENTS.md`), `lle_engine_run`, `ns4 render-patch`, `tools/quiet_filter_ablation.py`. Data (numbers and program names only, D20, D128): [synth-quiet-filter-w18.csv](data/synth-quiet-filter-w18.csv).
- **Question:** bean `ns4-q7fe`. Which native filter word or law keeps Danceflr Peak MW and Dramatic Opening 20 and 47 dB under the census median ([w15-synth-probes](w15-synth-probes.md) s5)? Which other synth programs more than 10 dB under it are explained?

## 1. Short answer

| Program | Cause | Fix (already on `main`, opt-in) | Tag |
|---|---|---|---|
| Danceflr Peak MW | layer A is raw filter type 3, played as LP12 at 311 Hz | `--synth-stage3` ([synth-filter-t3](synth-filter-t3.md)) | EMPIRICAL |
| Dramatic Opening | the default LFO swings the Ladder24 cutoff below the knob; the chip's LFO only opens it | `--synth-lfo-unipolar` ([synth-lfo-output](synth-lfo-output.md)) | EMPIRICAL |
| Dramatic Opening, the rest | the native triangle starts at its bottom, the firmware's at its top | `--synth-fw-lfo-gen` ([synth-lfo-law](synth-lfo-law.md)) | EMPIRICAL |

No new engine code is needed. `--synth-stage3` and `--synth-lfo-unipolar` are two of the four switches that pull request 1595 makes the default. `--synth-fw-lfo-gen` stays opt-in and belongs to the LFO phase work.

W15 ran the filter and envelope options only, so it did not reach the LFO switches, and it did not run `--synth-stage3`.

## 2. Ablation over the synth programs under -10 dB

The 12 programs of [census-2026-12-24](data/census-2026-12-24.csv) with a synth layer and `level_rel` under -10 dB, effects off, census note. dB relative to the census median gap; 0 is as loud as the typical program.

| Program | Stored | D1595 four | D1595 + factor 1.0 + envelope law | Filter off on both sides |
|---|---:|---:|---:|---:|
| Glow Chords Whl | -34.7 | -0.4 | -0.4 | -0.1 |
| Danceflr Peak MW | -20.4 | -3.3 | -3.3 | -3.3 |
| Time Warp Saw | -14.4 | -5.5 | -3.7 | -0.6 |
| Mirror Image Pad | -11.8 | -5.5 | -5.6 | +2.0 |
| Dramatic Opening | -46.8 | -11.9 | -10.3 | -4.1 |
| Short Chords | -19.8 | -17.4 | -8.4 | -6.4 |
| ScissorSplit Whl | -17.2 | -17.2 | +0.1 | -1.8 |
| ZigZag Arp J3 | -18.6 | -14.0 | -12.2 | -8.8 |
| J3 80 Underscore | -11.0 | -11.0 | -9.0 | -6.1 |

`Space Bass`, `Wooden Queen` and `TapePiano AT` read above the median on this measure (+5.7 to +16.8 dB stored): their census gap comes from effects or from the piano and sample parts, not from the filter.

- ScissorSplit Whl and most of Short Chords need the chip cutoff factor 1.0, which the owner kept opt-in ([D1467](../decisions/D1467-the-native-default-follows-the-firmware-flip-batch-2.md)).
- J3 80 Underscore and ZigZag Arp J3 stay 6 and 9 dB under with the filter off, so the rest is not the filter.

## 3. Dramatic Opening

Layer A: Ladder24, cutoff 73 Hz, envelope amount 0.31, keyboard tracking 1, drive 2, LFO to the cutoff (triangle, 0.26 Hz, amount 0.24). One field patched at a time, effects off, held level of the first 0.3 s in dBFS (EMPIRICAL, one run each):

| Patch | LLE | `--synth-lfo-unipolar --synth-filter-drive` |
|---|---:|---:|
| stored | -40.3 | -41.4 |
| filter off | -39.7 | -31.5 |
| LFO off | -45.8 | -44.4 |
| envelope amount 0 | -50.3 | -67.3 |
| envelope amount 0, LFO off | -76.7 | -68.1 |

- Stored, before the switches: native -76.9 against -40.3; with the LFO off both sides agree (-45.8 and -46.9).
- With the envelope at 0 and the LFO on, the LLE is 26 dB louder than with the LFO off: its LFO sits at the top from the first sample. `--synth-fw-lfo-gen` with `--synth-lfo-unipolar` gives -55.5, and -49.1 with `--synth-filter-drive --synth-filter-law 1.0 --synth-knob-words`, against -50.3.
- The LLE does not carry the LFO phase from PNO core 1 to core 2 ([synth-lfo-output](synth-lfo-output.md)), so it holds the start value. This run compares the start of the note only.

## Implications

- `ns4-q7fe` needs no new filter code. It closes when pull request 1595 merges; the LFO start phase is left to the LFO work.
- The filter's share of the remaining low programs is the cutoff factor and the envelope law, both waiting for the owner.

## Follow-ups

- Listen to or record Dramatic Opening before `--synth-fw-lfo-gen` flips: its first seconds depend on the start phase.

## Reproduce

`DIR` is the LLE image directory of [native-vs-lle-full-sound](native-vs-lle-full-sound.md) s6, `BK` the factory backup, `names.txt` the 12 entry names of section 2.

```bash
cargo build --release -p nord-core --bin ns4
cargo build --release -p nord-tools --bin lle_engine_run --bin lle_census_native
uv run python tools/lle_full_census.py run --work W --lle-dir DIR --backup BK --only-file names.txt
uv run python tools/quiet_filter_ablation.py --work W --lle-dir DIR \
    --out docs/research/data/synth-quiet-filter-w18.csv
```

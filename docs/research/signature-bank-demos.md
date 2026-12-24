# Signature sound bank demos against the core and the LLE

- **Checked date:** 2026-12-24 (core built at `f33c8a270`, LLE renders from `633b19252`; the 15 default core renders are byte-identical between the two; OS v1.66).
- **Sources (downloaded locally, never committed):** the nine Nord Stage 4 signature sound banks and their demo audio under `https://www.nordkeyboards.com/sounds/signature-sound-banks/<slug>/`, slugs `mr-klynik-stage-4-sound-bank`, `danny-lopez-signature-sound-bank`, `bryn-bliska-sound-bank-for-nord-stage-4`, `markus-jagerstedt-sound-bank`, `brandon-coleman-stage-4-sound-bank`, `filipe-martins-sound-bank`, `michael-bereal-sound-bank-ns4`, `sean-alexander-sound-bank-for-nord-stage-4`, `christian-almiron-sound-bank`. Download approved by the repository owner on 2026-12-24.
- **Question:** where does the emulator differ from the instrument on these demos, and is each difference a port gap (core against LLE) or something neither model has (LLE against recording)?
- **Data:** [signature-bank-demos.csv](data/signature-bank-demos.csv), [signature-bank-demos-tails.csv](data/signature-bank-demos-tails.csv), [signature-bank-demos-pitch.csv](data/signature-bank-demos-pitch.csv), [signature-bank-demos-velocity.csv](data/signature-bank-demos-velocity.csv), and the passages and switches in [signature-bank-demos.json](data/signature-bank-demos.json) (numbers and program names only). Tools: `tools/demo_notes.py`, `tools/demo_metrics.py`, `tools/demo_compare.py`.

Every number here is **EMPIRICAL**: one demo, one passage, notes estimated from the recording.

## 1. Result

Ranked by size and confidence. "Core" is the default render with `NS4_WAVE_TABLES` set.

| Rank | Difference | Demos | Core against LLE | LLE against recording | Confidence |
|---:|---|---|---|---|---|
| 1 | **Env To Pitch holds half its depth.** Core default settles 5.47 st below the note; the recording and the LLE settle on the note | Pitch Saw FLP | port gap | agree (within 0.8 st along the scoop) | **High** |
| 2 | **Unison on stage waves is missing by default.** Core default is mono where the LLE is -9.3 dB wide (Voyage BA), and -10.0 against -5.6 dB (i Saw it ALL). `--synth-stage-unison` lands within 1.5 dB of the LLE | Voyage BA, i Saw it ALL (Dirt 808 BA without a usable LLE) | port gap, closed by the opt-in | recording 10 to 16 dB wider still | **High** on Voyage BA, medium on i Saw (4.4 dB) |
| 3 | **LLE and `synth-combo-cutoff` are darker than the recording** on an Lp12 1800 Hz bass; the core default is closest (colour 2.4 dB, -4.3 dB above 4 kHz) | Voyage BA | core brighter than LLE by 6.5 dB at 1 to 4 kHz, 12.4 dB above 4 kHz | LLE -17.2 dB above 4 kHz (`synth-combo-cutoff` -21.6) | Medium |
| 4 | **Synth layer of a piano program is darker than the LLE** above 1 kHz (Lp24 175 Hz with delay and reverb) | EP Filtro FLP | core -9.9 dB at 1 to 4 kHz, -21 dB above 4 kHz | not measurable (LLE has no piano here) | Medium-low |

Withdrawn after review, when both channels were measured instead of the mix `(L+R)/2`:

- Pluck Penta FLP "both models brighter": the gap is at 1 to 4 kHz (not above 4 kHz as first written, where nothing is scored), and the core figure fell from +7.6 to +3.1 dB (LLE +11.4 to +6.8), inside its colour gap of 4 dB.
- i Saw it ALL "both models attack slower": the recording stays at 42 ms, but the core moved from 92 to 50 ms and the LLE from 77 to 108 ms. The measure is not stable on this passage.

Not found: a difference that can be pinned on the piano engine. Its colour gaps are inside the velocity uncertainty (section 4).

### 1.1 Rank 1 in numbers

Pitch of the lowest note of the first chord (MIDI units), time from the onset:

Made by `demo_notes.py trace` (section 5); the full table is [signature-bank-demos-pitch.csv](data/signature-bank-demos-pitch.csv).

| Time s | 0.15 | 0.25 | 0.4 | 0.6 | 0.9 | 1.2 | 1.8 | 2.5 |
|---|---|---|---|---|---|---|---|---|
| Recording | 43.25 | 45.12 | 46.47 | 47.22 | 47.82 | 47.94 | 48.01 | 47.67 |
| LLE | 44.02 | 45.43 | 46.63 | 47.42 | 47.89 | 47.98 | 48.02 | 47.98 |
| Core, `--legacy-synth-osc-env-morph` | 45.88 | 46.76 | 47.45 | 47.70 | 47.92 | 48.01 | 47.97 | 48.04 |
| Core default | 42.57 | 42.53 | 42.53 | 42.50 | 42.53 | 42.53 | 42.53 | 42.60 |

- Program: Env To Pitch, amount -0.55, decay 1050 ms.
- The core default is the firmware law of [D322](../decisions/D322-the-firmware-env-to-pitch-law-synth-osc-env-morph-is-the.md), whose envelope decay stops at 0.5 ([synth-osc-env-pitch](synth-osc-env-pitch.md) section 2, from recall captures run in the single core oracle).
- The full LLE (ARM and DSP running together) decays to the note on this program. So the depth of the law fits (the legacy +/-12 st law is shallower on the way up than recording and LLE) and the 0.5 end level does not.
- Probable place to look: the decay threshold, which [D210](../decisions/D210-the-oracle-scales-the-amp-attack-index-by-floorw-g-128-and.md) records as an image default the ARM never writes. A capture that never sees a later write would keep 0.5. **ASSUMED**, not checked.

## 2. Method

1. Each demo is paired with the program of the same name. The names match one to one; the pairing is **not verified** by anything else (notes estimated from the recording play back on any program).
2. Notes: Transkun for piano; a YIN tracker (`demo_notes.py track`) for mono synth lines; chord reading (`demo_notes.py chords`) for sustained chords; per key templates rendered by the core (`tools/template_transcribe.py`) for organ, pads and some pianos. No note list is committed.
3. One passage of 5 to 7 s per demo. Where the config says `auto`, the octave offset is the one whose render agrees best in pitch: Voyage BA -24, Dirt 808, Forte Lead and Three Lead -12.
4. The same notes, at velocity 90, go to the core (`ns4 render-patch`, default and candidate switches) and to the LLE (`lle_engine_run`, program recalled by the ARM from an EEPROM image).
5. Spectra and envelopes average the power of the left and right channels. Note estimation (step 2) still hears the mono mix.
6. Renders are aligned on their attacks. A 1 s window counts only when some renderer plays the recording's pitches (semitone spectrum cosine 0.80). **Share** is the fraction of windows that count.
7. **Pitch agreement** is the mean cosine of the whole passage. An LLE render under 0.70 is not used.
8. Colour is the gain removed third octave gap (render minus recording). Level is not compared.

## 3. Per demo

Colour in dB (lower is closer). "Core / LLE" is core against the recording / LLE against the recording. "C-L" is core against LLE, over its own share (1.00 unless given).

| Demo (bank, format) | Passage s, notes from | Share | Pitch agreement core / LLE | Colour core / LLE | C-L | Confidence | What the LLE cannot render |
|---|---|---:|---|---|---:|---|---|
| Pitch Saw FLP (Martins, MP3) | 0.2-7.1, chords | 0.88 | 0.71 / 0.89 | 7.1 / 5.0 (legacy switch 4.5) | 2.7 (share 0.12: pitch differs) | High for pitch, medium for colour | nothing; FX core units at half rate |
| Voyage BA (Lopez, WAV) | 0-7, YIN | 0.88 | 0.77 / 0.81 | 2.4 / 5.2 | 3.9 | Medium | nothing |
| i Saw it ALL (Lopez, WAV) | 4-9.2, templates | 0.83 | 0.90 / 0.91 | 1.6 / 0.9 | 1.7 (share 0.83) | Medium | nothing |
| Three Lead FLP (Martins, MP3) | 9.5-15.5, YIN | 0.86 | 0.82 / 0.80 | 4.8 / 3.6 | 2.5 | Medium-low | nothing |
| Forte Lead FLP (Martins, MP3) | 2-8, YIN | 0.86 | 0.81 / 0.84 | 4.7 / 2.6 | 2.3 | Medium-low | nothing |
| Pluck Penta FLP (Martins, MP3) | 6-12, templates | 0.86 | 0.84 / 0.80 | 4.0 / 3.9 | 2.7 | Medium-low | nothing |
| McJager B (Jagerstedt, MP3) | 7-13, templates | 0.57 | 0.79 / 0.76 | 4.3 / 5.2 | 4.1 (share 0.71) | Low (organ notes and rotary phase uncertain) | nothing |
| Wannabe Guit BB (Bliska, WAV) | 0-7, YIN | 0.88 | 0.88 / 0.67 | 3.1 / not used | not used | Low | the render does not hold the pitches; cause not found |
| Dirt 808 BA (Lopez, WAV) | 0-6.4, YIN | 0.75 | 0.85 / 0.30 | 1.0 / not used | not used | Medium-low (core only) | the sample layer (DLO 808) comes out wrong |
| EP Filtro FLP (Martins, MP3) | 13-20, templates | 0.12 | 0.73 / - | 4.1 / - | synth layer 5.5 | Very low against the recording | the piano (piano and synth do not run together) |
| Twilite EP (Bereal, MP3, decrackled) | 13-20, templates | 0.88 | 0.89 / - | 3.0 / - | synth layer 2.2 | Low (velocity, post-processing) | the piano |
| Pure (Klynik, WAV) | 13-20, Transkun | 1.00 | 0.86 / 0.52 | 3.8 / not used | not used | Low (velocity) | piano release: notes pile up |
| TripVibe (Klynik, WAV) | 13-20, templates | 0.62 | 0.81 / 0.39 | 2.7 / not used | not used | Low | piano release |
| Vynl Wrpt Saloon (Bereal, MP3, decrackled) | 14-20, templates | 0.86 | 0.82 / 0.00 | 3.7 / not used | not used | Low | silent (upright on layer B) |
| Pno Samba FLP (Martins, MP3) | 36-42, Transkun | 0.86 | 0.82 / 0.32 | 3.6 / not used | not used | Low | piano release (two pianos) |

No sample or piano library was missing: each bank carries the sounds its programs name, and no stand-in was used.

Two faults of the LLE piano route, both worked around in `demo_compare.py`: an ARM undefined instruction after a sustain pedal release (CC64 is folded into note lengths), and after two events on one tick (events are spread 1 ms apart).

### 3.1 Stereo width (side over mid, dB; -120 is mono)

| Demo | Recording | Core | Core `--synth-stage-unison` | LLE |
|---|---:|---:|---:|---:|
| Voyage BA | 6.9 | -120 | -9.9 | -9.3 |
| i Saw it ALL | 4.9 | -10.0 | -4.1 | -5.6 |
| Dirt 808 BA | 10.4 | -87.8 | -43.0 | -25.9 (not usable) |
| Pluck Penta FLP | 2.2 | -10.4 | -10.4 | -7.1 |
| Three Lead FLP | -11.4 | -23.6 | -23.6 | -23.7 |

Voyage BA, i Saw it ALL and Dirt 808 BA are WAV files of one author, so a widener on those demos cannot be ruled out: the excess over the LLE is not evidence yet.

### 3.2 Switches

| Switch | Better | Worse | No change |
|---|---|---|---|
| `synth-combo-cutoff` (seven switches) | Wannabe Guit BB (colour 3.1 to 2.2 dB) | Voyage BA (2.4 to 6.1), Pluck Penta FLP (4.0 to 5.1) | Pitch Saw, Three Lead, Forte Lead, i Saw, Dirt 808 (within 0.2 dB) |
| `--synth-stage-unison` | Voyage BA and i Saw width, towards the LLE | none in colour | programs without unison |
| `--legacy-synth-osc-env-morph` | Pitch Saw (pitch; colour 7.1 to 4.5) | not tested elsewhere | |
| organ `b3-processor` with `b3-scanner` | - | - | McJager B (colour 4.3 to 4.2) |
| `--firmware-all` | - | McJager B (4.3 to 5.2) | every other demo |

### 3.3 Release and reverb tails

The slope of the last release of each whole demo against the default core is in the tails table. It depends on the estimated last note off and pedal, so it is **low confidence** everywhere. Within 3 dB/s: Three Lead, Pure, Pluck Penta. The largest gaps (Pno Samba, EP Filtro, Vynl) are piano demos whose pedal is unknown.

## 4. Limits

- **Velocity and level are not validated.** All notes are played at velocity 90; fitting velocity would hide errors. None of the synth programs here routes velocity to the filter, so their colour is not affected. Piano colour is: rendering at 60 or 120 instead of 90, over the same windows, moves the 1 to 4 kHz gap by up to 15 dB (Pure -3 to +7, TripVibe -6 to +19, Pno Samba -14 to -1, Twilite -8 to +22; [velocity table](data/signature-bank-demos-velocity.csv)).
- MP3 is lossy (Martins, Jagerstedt, Bereal and others). The two Bereal demos are labelled decrackled. Any demo may have been mixed or widened.
- Notes are estimates. Template notes are fitted with the core's own renders, which favours the core.
- The LLE is not the instrument, and its FX core units run at half rate.
- Coverage: 15 of 67 demos. Not analysed: 21 with an arpeggiator or pattern, 21 with four or more parts or a split of three (notes cannot be attributed to parts), and 10 simpler ones not reached (Moon Slide BC, Mikes Whip Xtn, Hire DLOPEZ, Nice PL, EP N Da Air, Noirbed, Klynikallin, KlynikChuuch, Synth Wav80, AfroBean).

## 5. Reproduce

All vendor derived files (WAVs, note lists, programs, renders) stay under `.reference/`, which is ignored. With `W=.reference/sig/work`:

1. Put each bank in its own directory under `.reference/sig/`. `$W/sel.ns4b` is a stored zip of the chosen programs and the sounds they name, with the bundle paths (`Program/...`, `Piano/...`, `Samp Lib/...`); `$W/only.txt` lists the program paths.
2. Demo audio to `$W/<Program_name>.wav` (spaces as `_`, 48 kHz 32 bit float, ffmpeg).
3. Note lists to `$W/notes/<Program_name>[.tpl].json`, as the config names them:
   - YIN: `python tools/demo_notes.py track IN.wav OUT.json` (defaults).
   - Pitch Saw: `demo_notes.py chords` with `--segments 0.25:3.65,3.72:7.05,7.1:10.15,10.25:13.45,13.5:14.12,14.18:14.9,14.95:15.58,15.62:16.28,16.32:16.97,17.02:17.68,17.72:18.38,18.42:19.05,19.1:19.72,19.76:21.85,21.9:23.45,23.52:25.15,25.22:28.1,28.18:29.6,29.66:31.35,31.45:34.3`.
   - Transkun, then `python tools/midi_events.py IN.mid --out OUT.json`.
   - `.tpl`: `tools/template_transcribe.py templates` (preset `organ` for McJager B, else `synth`; run without `NS4_WAVE_TABLES`), then `transcribe`.
4. Build and run:

```bash
cargo build --release --bin ns4 --bin lle_engine_run --bin lle_census_native
target/release/lle_census_native $W/sel.ns4b $W/census --only-file $W/only.txt --ticks 2000 --jobs 1 --event 100:on:60:100
export NS4_WAVE_TABLES=<OS 1.66 update>
D=docs/research/data
A="--config $D/signature-bank-demos.json --work $W --backup $W/sel.ns4b --index $W/census/index.jsonl"
uv run python tools/demo_compare.py $A --lle-dir <images> --out $D/signature-bank-demos.csv
uv run python tools/demo_compare.py $A --tails --out $D/signature-bank-demos-tails.csv
uv run python tools/demo_compare.py $A --velocities 60,90,120 --out $D/signature-bank-demos-velocity.csv \
    --only "Pure,TripVibe,Vynl Wrpt Saloon,Pno Samba FLP,EP Filtro FLP,Twilite EP"
P=$W/core/Bank_H__Pitch_Saw_FLP
uv run python tools/demo_notes.py trace $D/signature-bank-demos-pitch.csv recording=$W/Pitch_Saw_FLP.wav \
    lle=$W/lle_work/Bank_H__Pitch_Saw_FLP/lle/Bank_H__Pitch_Saw_FLP.wet.wav \
    core-legacy=$P/legacy-osc-env.wav core-default=$P/default.wav --lo 34 --hi 49
```

The LLE images are built as in [native-vs-lle-full-sound](native-vs-lle-full-sound.md) section 6.

## Implications

- The D322 default is wrong on the one program here that exercises it. It should be rechecked in the full LLE on the other factory programs with Env To Pitch ([synth-osc-env-pitch](synth-osc-env-pitch.md) section 4) before anything changes. The same 0.5 stop is in the amp and filter chains behind `--synth-fw-adr-law` ([D210](../decisions/D210-the-oracle-scales-the-amp-attack-index-by-floorw-g-128-and.md)).
- The case for flipping `--synth-stage-unison` rests on the LLE (Voyage BA clearly, i Saw it ALL by 4.4 dB). The recordings do not settle it (section 3.1).
- `synth-combo-cutoff` scored well against the LLE ([native-vs-lle-sweep](native-vs-lle-sweep-2026-12-23.md)); on Voyage BA the recording sides against both.
- No constant was tuned to any of these recordings, and none should be.

## Follow-ups

- Read the decay threshold in the running LLE after a recall, and find the ARM or DSP write that sets it (OQ98).
- Render Voyage BA in the LLE with the amp off to see whether the dark top is the filter or the half rate FX units.
- Find why the LLE does not hold the pitches of Wannabe Guit BB, renders the DLO 808 layer wrong, and is silent for the layer B upright.
- Fix or report the two piano route faults of `lle_engine_run`.
- Analyse the ten simpler demos left.

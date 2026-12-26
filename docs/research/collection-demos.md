# Lo-Fi, Supreme Horns, Spitfire Quintet and Symphobia demos against the core

- **Checked:** 2026-12-26. Core built from `main` at `4c90019c`. **No Nord OS update file** (`ns4 firmware status`), so renders use the built-in fallbacks. **The LLE was not run.**
- **Sources (downloaded to a directory outside the repository, deleted afterwards):**
  - Pages `https://www.nordkeyboards.com/sounds/sound-collections/{lo-fi-collection,supreme-horns,spitfire-string-quintet,symphobia}/`.
  - Demo audio linked there: 7 WAVs (Lo-Fi), 24, 10 and 16 MP3s.
  - The Nord Stage 4 download of each page (`/wt/api/main/v1/download/sample_instruments/20/collection/{2353,2288,2072,359}/`). Lo-Fi: 32 programs, 12 `.npno`, 39 `.nsmp4`. The other three: sample instruments only (24, 10, 16), **no programs**.
  - Download approved by the repository owner.
- **Question:** what do these demos show about the core, and is each difference a port gap (core against LLE) or something neither model has?
- **Data:** [data/collection-demos.csv](data/collection-demos.csv) (derived numbers only).

Every number is **EMPIRICAL**: notes estimated from audio, unknown demo processing. No constant was changed or fitted.

## 1. Limits, read first

| Limit | Effect |
|---|---|
| No OS update file and no LLE chip images in the session, and fetching them was outside the approved download | **No difference below is classified as port gap or missing from both.** All are core against recording |
| No transcriber (Transkun was not installed, for the same reason). Notes come from `tools/demo_salience.py`, a multi-pitch salience estimator for mixed windows (the trackers in `tools/demo_notes.py` and the templates of [signature bank demos](signature-bank-demos.md) were not tried) | Colour depends on the notes. Velocity is fixed at 80. Level, attack, release and tail are not compared |
| Lo-Fi demos are produced tracks: drums, and several programs | Only drum-free intro and outro windows are used. Which program plays in a window is read from the demo title |
| Horns and strings demos have no program | Each sample is played by an init synth program (made from a Lo-Fi program: one sample layer, filter and effects off, release 300 ms). The demos' own settings, processing and sample version are unknown (Symphobia previews are named 3.0, the samples 4.1) |

`match` is the median per-frame correlation of the semitone spectra of render and demo. `chance` is the same with the demo rotated by half the window. A row whose `match` is near `chance` cannot be read.

## 2. Method

1. `python3 tools/demo_salience.py <demo> <start> <end> notes.json` for each window.
2. One `*.pair.json` per window, then `python3 tools/score.py run --out OUT --pairs DIR` ([score-tool](score-tool.md)). `colour` is the mean third-octave gap with loudness removed; `low`, `mid`, `high`, `air` are signed core minus demo over 25 to 225, 225 to 2250, 2250 to 9000 and 9000 to 18000 Hz. `air` 0.0 can mean that no band counted.
3. The Lo-Fi split programs hold a second sample layer that only the top keys trigger. Note 100 is added for the whole window in `Lofi guitar`, `Lofi Ep 1` and `Lofi piano 3` (**ASSUMED**: the player pressed one such key). Without it those three read 8 to 19 dB dark at 2.25 to 9 kHz; with it, -3 to +8 dB.
4. Velocity 30 and 127 give identical metrics for the horn and string samples tried: the init program has no velocity route. So the estimate's fixed velocity is not the cause of their differences, and a velocity law in the demo cannot be tested.

## 3. Sample instruments

| Collection | Demos compared | Colour gap min / median / max (dB) | Width, core minus demo (dB) |
|---|---:|---|---|
| Supreme Horns | 24 of 24 | 1.7 / 3.4 / 7.2 | -1.5 to +1.9 |
| Spitfire String Quintet | 9 of 10 | 0.9 / 1.7 / 3.8 | -1.8 to +0.5 |
| Symphobia | 16 of 16 | 1.1 / 2.4 / 3.4 | -4.6 to +1.7 |

Semitone content and stereo width mostly follow the demos, so sample decoding and key zones show no gross fault (fine tuning was not measured). `XSoft` of the quintet has no sample of that name in the download. The horn chance level reaches 0.70 on the short articulations, so their `match` of 0.8 says less than a string row.

| Difference | Rows | Port gap or neither model | What would decide it |
|---|---|---|---|
| Core brighter at 2.25 to 9 kHz (+6 to +12 dB) and above 9 kHz (+13 to +22 dB) on the soft horns | Classic MrcSoft and Soft, Soul Soft, Modern Soft | Not classified | The demos' program settings. A filter or velocity route in the demo would explain it, and so would an instrument preset the core ignores |
| Core darker (-8 dB at 2.25 to 9 kHz) | Spitfire Soft | Not classified. Opposite sign to the soft horns | Same |
| Core narrower by 4.6 dB | Symphobia FastAtk Cls (the Amb twin is -1.5) | Not classified | A dry recording |
| Core brighter above 9 kHz (+8 to +16 dB) on the plain and Fp horns | The 8 plain and Fp rows | Not classified. MP3 coding limits what 9 kHz and up can say | Lossless demos |

## 4. Lo-Fi programs

| Program (window) | Readable | Colour (dB) | What differs | Port gap or neither model |
|---|---|---:|---|---|
| Lofi Ep 1 (in, out) | yes | 3.4, 4.7 | **Width: core 6.3 to 6.4 dB narrower.** Above 9 kHz -12 to -13 dB | Not classified. [EP Classics](ep-classics-demos.md) found the same width sign on reverb programs, with the LLE narrower still |
| Lofi guitar (in, out) | weak (match 0.6) | 3.5, 3.9 | With note 100, +6 to +8 dB at 2.25 to 9 kHz | Not classified. The sign depends on the assumed key |
| Lofi piano 3 (in, out) | no: match near chance | 4.2, 4.8 | Core narrower by 3.5 to 4.3 dB, not trusted | |
| Lofi studykeys 2 (in, out) | yes | 4.8, 7.7 | Out window: core -18 dB at 2.25 to 9 kHz and -8 dB at 225 to 2250 Hz. In window: -0.3 dB at 225 to 2250 Hz | Not classified. The program has no morphs, so the window probably holds another part |
| Dusty Saw (in) | yes | 4.9 | Core -6 dB at 225 to 2250 Hz | Not attributable: a Control Pedal morph opens both filters, and pedal 64 overshoots the gap |
| Cassette Synth 3 (in), 1 (out) | yes | 3.5, 4.5 | Core -5 and -10 dB at 2.25 to 9 kHz. Pedal 64 narrows the second to -6 dB | Not attributable (pedal position, program assignment) |
| Grandpas trumpet (out) | yes | 4.6 | Core -8 dB below 225 Hz | Not classified |
| Gramophone orch (out, 3.5 s) | no: chance 0.73 | 3.2 | | |

The other 23 programs of the bundle have no demo.

## 5. Fixed here

`score.py` gave pairs that differ only in `flags`, `start_s`, `window_s`, `backup` or `lle` the same row id, so they rendered to one WAV file. The id now covers them (`test_pairs_that_differ_only_in_flags_or_windows_get_their_own_id`).

No engine change: nothing here is confirmed by firmware or the LLE.

## Implications

1. To classify anything, rerun with the OS v1.66 update file and the LLE images, starting with: the soft horns and Spitfire Soft (timbre), `Lofi Ep 1` (width).
2. Sample instrument previews are a weak reference: no program, and lossy. Lossless recordings with a known program and MIDI would settle more than all 50.

## Follow-ups

- Check whether a `.nsmp4` carries its own filter or velocity settings that a new program loads on the instrument, and whether the core reads them.
- Rerun the Lo-Fi windows with Transkun notes.

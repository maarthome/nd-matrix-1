# Nord Piano Library demos: French Harpsichord, and pedal events on grands and uprights

- **Checked:** 2026-12-26 (`main` at `e6a25931`, OS v1.66, factory bank RevK v1.66)
- **Sources (downloaded locally, never committed):** the demo audio of the [French Harpsichord 1D](https://www.nordkeyboards.com/sounds/piano-library/french-harpsichord-1d/) page (one mp3, 33.4 s) and 57 demo files from 27 grand and upright pages of the [Nord Piano Library](https://www.nordkeyboards.com/sounds/piano-library/); Transkun for harpsichord notes; `ns4 render-patch` of the factory `French Harpsi` program. The measurement scripts are scratch files and are not committed.
- **Question:** what do these demos show about the harpsichord sound against our render, and is there an isolated pedal event that [piano-pedal-noise-compare](piano-pedal-noise-compare.md) (signature banks only) missed?

Every number is **EMPIRICAL**. No default or constant changed. Which instrument, effects and settings made any of these demos is not stated.

## 1. French Harpsichord

Notes, velocities and pedal are estimated from the audio. The program adds a Stage reverb.

| What | Result |
|---|---|
| Key-off | The default render is far too loud |
| Timbre | Default within 3 dB in every octave, 63 Hz to 16 kHz |
| Held decay | Final chord within 2 dB over 1.5 s |

**Key-off**, level 150 ms after the release against the 0.3 s before it (dB):

| Release | recording | default | `--legacy-piano-keyup` | plus `--legacy-reverb-ring-words` |
|---|---:|---:|---:|---:|
| 16.6 s | -19 | +9 | -13 | -16 |
| 31.1 s (final chord) | -14 | +7 | -7 | -8 |

- The default is 21 to 28 dB above the recording.
- With both switches the first 400 ms stay 1 to 7 dB above it. The demo's effects are unknown, so the rest is not attributed.
- It agrees with [ep-classics-demos](ep-classics-demos.md), [walkthrough-video-hardware-check](walkthrough-video-hardware-check.md) and [web-recordings-piano-fx](web-recordings-piano-fx.md).

**Timbre** was measured in 120 ms windows after 10 note onsets that are clear of any release, because the loud key-off otherwise skews the average. Scaling the estimated velocities by 0.6 moves the upper octaves by up to 5 dB, so no finer claim is made.

**Cannot show:** the velocity law or the touch switches (no known velocities), absolute level, or a fair residual for the key-off.

## 2. Pedal events in the grand and upright demos

Searched: the lead before the first note, the tail after the last one, and quiet-floor transients elsewhere (10 ms windows, a rise of 10 dB, at least 20 dB under the file's loud level).

- **No page mentions pedal noise.** Two pages say reverb was added. Whether a pedal noise file was loaded cannot be told.
- **Most transients are notes:** nearly all are strongly tonal, many at the same 89 s mark of the "Dynamic" demos.
- **One candidate**, not attributable:

| Demo | Time | Level | Energy | L/R correlation |
|---|---|---|---|---:|
| `Mellow_Bosendorfer_2` ([Mellow Upright](https://www.nordkeyboards.com/sounds/piano-library/mellow-upright/) page) | 0.13 to 0.45 s, before the first note | peak -59 dBFS, 46 dB under the demo's notes | 40 to 200 Hz, no harmonic series | 0.84 |

- It looks like a soft low thud. It could be a pedal press before playing, or room, handling or file noise. One event with no release to pair it with proves neither.
- `Black_Upright` has a fainter lead-in noise at 0.12 s (54 dB under the notes), then a soft F2 note at 0.55 s. Not usable.
- **Not used for tuning.** The finding of [piano-pedal-noise-compare](piano-pedal-noise-compare.md) s1 stands for the demos: no usable pedal event.

## 3. A pedal noise video from a real Stage 4

A video of a Stage 4 playing `White Grand` with Pedal Noise on, supplied by the owner (third-party pedal, Kawai F10-H, pedal type SP-2; phone microphone, chord velocity unknown). The orchestrator session measured the video; **this note's author did not open it**, so the hardware column is theirs and not re-checked. The renders were re-run here: factory `White Grand`, a 0.3 s `CC64` ramp, peak against an 80 velocity chord (C3 G3 C4 E4, C5 = 72).

| Peak against the chord, dB | Stage 4 video | default model | `--salamander-pedal-noise` |
|---|---:|---:|---:|
| Pedal press | about -33 | -15.7 | -29.0 |
| Pedal release | not reported | -13.9 | -36.2 |

- Video, also reported: toggling the pedal type gives a thud 1 to 6 dB under the chord, 78 Hz dominant (20.7 and 23.3 s).
- The default press is about 17 dB louder against the chord than on the video, the opt-in voicing about 4 dB.
- A phone microphone cuts low frequencies and may run a level control, and the chord velocity is unknown, so these are rough. The direction agrees with the recordings in [forum-two-grands-reverb-smp](forum-two-grands-reverb-smp.md) s4.
- **No default changes; the owner decides** ([D1424](../decisions/D1424-modelled-pedal-noise-is-the-default.md)).

## Implications

- The loud key-up default now disagrees with recordings of acoustic pianos, electric pianos and a harpsichord. A change is the owner's call.
- Public Nord demos are unlikely to give the pedal noise. The video of s3 is the first pedal-only hardware evidence, at phone quality; a line recording would fix the level.

## Follow-ups

1. An owner recording: sustain pedal down and up, no notes, with the pedal noise file named.

# Two more forum programs: Stage tails, pedal noise and the SMP post stage

- **Checked:** 2026-12-26 (`main` at `3332c278`; LLE built from the branch of PR 1710 at `c47f0ebf`; OS v1.66)
- **Sources (local, never committed):** two `.ns4p` with one recording of a real Stage 4 each, shared on a user forum (threads 24443, mp3, and 27487, 24-bit WAV) and supplied by the owner; `Grand Imperial Lrg 6.1` and `Bright Grand Med 6.1` from the public Nord Piano Library; factory bank RevK v1.66; Transkun for notes and pedal; `ns4 render-patch`; `lle_engine_run`; [`tools/demo_tail.py`](../../tools/demo_tail.py). Band and pedal step figures come from scripts that are not committed.
- **Question:** what do these recordings decide about `ns4-vkfv`, `ns4-xndm`, piano touch, string resonance, pedal noise and the SMP post stage finding of PR 1710 (the gates crossfade between the unfiltered voice mix and the IIR accelerator output)?

Every number is **EMPIRICAL**: one recording, notes estimated from it. No constant or default changed.

## 1. Result

| Item | Result | Weight |
|---|---|---|
| Stage reverb (`ns4-vkfv`, OQ21c) | The default tail decays at about half the recorded rate. The captured words follow the first 0.6 s within 1 dB | Strong for "default too long"; a third kind of source after [web-recordings-piano-fx](web-recordings-piano-fx.md) s3 |
| Pedal noise (`ns4-pdnr`) | The default modelled noise is audible, the recording has none | Strong; third recording |
| Two grands, colour | Core within 0.9 dB mean (252 Hz to 8 kHz bands) | Good agreement at the transcribed velocities |
| SMP post stage (PR 1710) | The recording cannot decide; it leans to the accelerator being on | Weak |
| String resonance (`ns4-strr`), touch | Not decidable | none |
| Sample pitch (`ns4-xndm`) | Not usable | none |

## 2. What each recording holds

**24443** (23.4 s). Two layered grands to 10.7 s; then three short string chords of scene II (10.76, 13.28, 15.82 s), each followed by its tail; then mixed playing.

**27487** (22.6 s). Every transcribed note is at key 67 or above. The split is at F4 (key 65): the synth sample layer covers it and above, piano A up to key 77. The sample is in neither the factory bank nor the vendor catalog by name hash, so it is probably the poster's own. **There is no piano-only section**, and the core render plays a stand-in oscillator for the missing sample. Nothing below uses this file.

## 3. Stage tails

Level every 0.15 s from each stab, dB re the piano section, first two stabs:

| Source | From 12.05 s on (after the release) | T60 (`demo_tail.py tail`) |
|---|---|---:|
| recording | -13 -18 -24 -30 -38 -43 -47 -52 -57 | 1.55 and 1.52 s |
| core default | -11 -15 -17 -22 -25 -29 -31 -35 -35 | no straight fall in the fit window |
| `--legacy-reverb-ring-words` | -13 -18 -23 -29 -37 -46 -54 -62 -70 | 1.34 and 1.32 s |
| `--legacy-reverb` | -12 -18 -26 -30 -34 -37 -42 -48 -51 | 2.0 s (one stab) |

- The units involved are Stage (piano, type 6) and Stage chorale (synth strings, type 7).
- All renders share the program, notes and string release, so the difference is the reverb.
- The default is 22 dB above the recording 1.2 s into the tail. An mp3 does not add or remove that.
- [reverb-lle-double](reverb-lle-double.md) has the LLE at 4.5 s for these types, so the LLE disagrees with the recording too.

## 4. Pedal noise, colour, switches

Five pedal presses of the first 10.7 s fall clear of any note onset. Median level change over 60 ms:

| Band | recording | core default | `--salamander-pedal-noise` |
|---|---:|---:|---:|
| 25 to 60 Hz | -3.2 | +21.8 | +5.2 |
| 60 to 150 Hz | -6.5 | +13.9 | +0.2 |

Octave bands of the same section, core minus recording (dB, each against its own 252 Hz to 2 kHz mean):

| Render | 63 | 126 | 252 | 504 | 1k | 2k | 4k | 8k |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| default | +12 | +7 | -1 | -1 | 0 | +2 | 0 | -1 |
| `--salamander-pedal-noise` | -2 | -3 | -1 | -1 | 0 | +2 | 0 | -1 |

- The low-frequency excess is the modelled pedal noise ([D1424](../decisions/D1424-modelled-pedal-noise-is-the-default.md)); see [forum-resonance-hey-brother-hardware](forum-resonance-hey-brother-hardware.md) s7.
- `--firmware-piano-string-res` changes no band by 0.5 dB. `--firmware-piano-resonance-voices` and `--firmware-piano-touch` render byte for byte as the default here.
- Touch (Light and Heavy layers) cannot be judged with estimated velocities.
- The recording is nearly mono (side over mid -19 dB, core -8 dB). Cause unknown; the recording chain is one.

## 5. SMP post stage (PR 1710)

Both runs: the two grands on the SMP (`--library-second`, `--library-layer-second B`), firmware routing, first 10.7 s, sustain pedal folded into note lengths.

| Run | Setting |
|---|---|
| accelerator off | `--smp-gates` (gates held open: the unfiltered voice mix) |
| accelerator on | `NS4_LLE_IIR_ACCEL=1`, gates left closed (the filtered output) |

Gates closed without the accelerator is silent ([smp-gate-job](smp-gate-job.md) s7 on that branch), so it is not a third case.

| Source, minus recording | 63 | 126 | 252 | 504 | 1k | 2k | 4k | 8k | Mean abs, 252 to 8k |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| LLE, accelerator off | +15 | +19 | -1 | -4 | -1 | +7 | +17 | +26 | 9.3 |
| LLE, accelerator on | +12 | +17 | -2 | -2 | +1 | +3 | +8 | +14 | 5.2 |
| core default | +12 | +7 | -1 | -1 | 0 | +2 | 0 | -1 | 0.9 |

**Can the recording tell the two apart?**

- The two runs differ by 3 to 12 dB from 2 kHz up and by 1 to 2 dB from 252 Hz to 1 kHz. That is more than an mp3 changes below 11 kHz, so at a known velocity it could.
- The velocity is not known. Scaling the transcribed velocities by 0.6 to 1.3 moves the core's 4 kHz band from -12 to +4 dB and 8 kHz from -21 to +6 dB. That covers the difference.
- **So it cannot.** At the transcribed velocities the accelerator-on run is closer. This uses the core's velocity sensitivity as a stand-in for the LLE's (ASSUMED).

**Why this LLE is not a tone reference here.** Both runs are far brighter than the recording and the core, and both are wide (side over mid 0 dB against -19). The two-piano route was fixed with `--library-layer-second` and has not been verified since ([forum-three-programs-hardware-vs-models](forum-three-programs-hardware-vs-models.md)). Reverb type 6 is one setting for the run, and program EQ and dynamics compression on the piano were not checked.

## Implications

- OQ21c: three independent kinds of material now say the default Stage tail is too long. The fix belongs in the firmware work (line lengths and words), and a default change is the owner's call.
- D1424: the modelled pedal noise is again not in a recording. Owner's call.
- PR 1710: do not cite this recording for or against it.

## Follow-ups

1. A single-piano recording at known velocities would decide PR 1710; a one-piano program also avoids the unverified route.
2. Check the two-piano LLE route against one-piano runs before using it for level or width.
3. Trace which reverb line lengths the ARM sends on a program load for types 6 and 7.

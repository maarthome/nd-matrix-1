# Piano release "wuup" (issue 1721): the key-up sample swells back

- **Checked:** 2026-12-26, tags `v0.1.17` and `v0.1.18`, `main` at `e6a25931`, OS v1.66.
- **Sources (local, never committed):** factory bank v1.66, OS v1.66 update file, ARM harness (`tools/arm_piano_keyup.py`), LLE (`lle_engine_run`, SMP bus tap).
- **Question:** why does every piano release in the v0.1.18 plugin make a sweep-like "wuup", and does the firmware do the same?

## 1. Cause

The firmware key-up level, default since D1594. No pitch moves: the partials keep their frequencies and the level swells back over the first 20 to 60 ms after the key-up.

Engine renders, note 60, velocity 100, released at 1 s, nine factory piano programs. EMPIRICAL.

| Check | Result |
|---|---|
| v0.1.18 default, loudest 20 ms after the key-up over the 50 ms before it | +5 to +22 dB |
| v0.1.18 `--legacy-piano-keyup` | -2 to +7 dB |
| v0.1.18 `--legacy-piano-dyn-comp-law` | release as the default |
| v0.1.17 default | release decays from the held level, no swell |
| 44.1, 48, 96 kHz; blocks of 1, 16, 32, 64, 512 frames | same within 0.5 dB (three programs) |
| Soft Release, soft pedal, Dyn Comp 3 (Felt Upright, Velvet Grand) | still +12 to +17 dB |
| Plugin note-off path, voice stealing, string resonance | not involved: one note on a bare engine shows it |
| Sample loop and pitch at release | the key-up stroke does not loop; no pitch change in the spectrogram |

## 2. It grows with the hold time

The level word does not depend on how long the key was held.

- **ARM:** every SMP write of the note-off is identical for holds of 8 ms and 1 s (Velvet Grand, velocity 90). With the tick counter moved 100 s forward, the key-up voice words are the same too. VERIFIED (ARM run).
- **LLE** (ARM and SMP code, bus tap), rise at key-up over the 40 ms before it:

| Hold | LLE | Native v0.1.18 law | Native old law |
|---|---|---|---|
| 0.33 s | +7.2 to +11.1 dB | +4.8 to +9.7 dB | -1.1 to -0.5 dB |
| 4 s | +37 to +41 dB | +29 to +32 dB | +13 to +16 dB |

Programs: Astoria Grand, Felt Upright, Velvet Grand. After 4 s the key-up is as loud as the strike or louder.

So the port follows the firmware voice path. The instrument does not sound like that in three sets of recordings ([walkthrough-video-hardware-check](walkthrough-video-hardware-check.md), [ep-classics-demos](ep-classics-demos.md), [web-recordings-piano-fx](web-recordings-piano-fx.md)). What lowers the key-up on the instrument is not traced; the post stage did not change the relation at the hold tried here or in [ep-classics-demos](ep-classics-demos.md).

## 3. What is left after the fix

`main` at `9cdbb32f` (after D1726), nine programs, note 60, velocity 100: loudest 20 ms after the key-up over the 50 ms before it. EMPIRICAL.

| Hold | Default (old law) | `--piano-keyup-fw` |
|---|---|---|
| 1 s | +0 to +9 dB, median +2 | +7 to +25 dB, median +16 |
| 4 s | +8 to +28 dB, median +20 | +19 to +45 dB, median +37 |

The old law's level does not follow the note's fade either. D1726 (hold decay on held notes, after v0.1.18) makes that fade faster, so a long held note rises more at key-up than in v0.1.17.

## Reproduce

```bash
ns4 render-patch "Program/Bank A/Felt Upright.ns4p" --backup "$B" --frames 96000 --hold 48000 --wav out.wav [--piano-keyup-fw]
```

ARM: add `[("on", 90, hold), ("off", 0, 2000)]` to `arm_piano_keyup.SCENARIOS`. LLE: `tools/lle_full_census.py` with `NOTE_OFF` moved later.

## Implications

- The key-up level is opt-in again ([D1760](../decisions/D1760-piano-key-up-level-is-opt-in-again.md)).
- An LLE bus tap match does not show that the instrument sounds that way.

## Follow-ups

1. Find what attenuates the key-up on the instrument (SMP record or a later stage).
2. A dry recording of one note held long and let go.
3. The default key-up after a long hold still rises (section 3, bean `ns4-m2rq`).

# More public recordings and board photos for the open hardware items

- **Checked:** 2026-12-26.
- **Sources (local, never committed):** YouTube audio, captions, chapters and short video sections (read with `yt-dlp`); seven lossless WAVs of the [Bonedo review](https://www.bonedo.de/artikel/clavia-nord-stage-4-test/); the [Audiofanzine review](https://fr.audiofanzine.com/synthe-numerique/clavia/nord-stage-4-73/editorial/tests/test-du-nord-stage-4.html) page; a [Syntaur main board listing](https://syntaur.com/shop/circuit-boards/main-board-nord-stage-4-ha88); the board photos already in `.reference/mainboard/`. Leads came from `agy` text search, web search and `yt-dlp` search. The Nord User Forum was not opened.
- **Question:** is there new public material that closes ns4-zf7l, ns4-zyx9, ns4-vkfv, ns4-om1b, ns4-dxud, ns4-96r4, ns4-xndm, ns4-lvc1 or ns4-lla5?

**No item closes.** The list below is what is worth a second pass.

## Method and limits

| Step | How | Limit |
|---|---|---|
| Long notes | Onset gaps and monotone 1 s level windows over the audio of 15 videos and 7 WAVs | Instrument, notes and settings cannot be told from level and spectrum alone |
| OLED settings | Windows built-in OCR on 40 sampled frames | No setting or program name was read. Video frames were not looked at otherwise |
| Speech | YouTube captions and chapters | A caption says what was talked about, not what sounded |

## Per item

| Item | Best new material | Verdict |
|---|---|---|
| zf7l, note held 10 s | [Kraft Music, All Playing No Talking](https://www.youtube.com/watch?v=M9NXOJsOXsw) 1:46: level falls -12 to -28 dB over about 15 s, then drops fast (a release) | **Weak.** A chord, not one note; the piano sound is a guess (decaying level only) |
| zyx9, pedal release on synth | [DSoundman, split with different sustain settings](https://www.youtube.com/watch?v=59tj_HjI6iE) 5:53 to 6:50 (captions: sustain pedal held, per-layer pedal on and off) | **Weak.** Speech over the playing; pedal timing is not visible in the audio |
| vkfv, reverb 3 and 4 alone | [Bonedo](https://www.bonedo.de/artikel/clavia-nord-stage-4-test/) `18_NordStage4_SpringReverb.wav` (lossless, 13 s, tail after the last chord); [DSoundman, cloud reverb](https://www.youtube.com/watch?v=YHlVcZ-fH98) from 1:28 (Cathedral); [PianoManChuck](https://www.youtube.com/watch?v=gCZ0_yr7ly0) 27:58 Spring, 28:52 Booth, 29:25 Cathedral; [Dave Mackay for Nord](https://www.youtube.com/watch?v=mPWD8UNqJ5o) 7:49 Stage, 8:35 Hall, 9:15 Cathedral | **Partial.** None states amount and size, none has the dry take of the same notes. Whether these are types 3 and 4 of the program field was not checked |
| om1b, dxud, unison | PianoManChuck 36:07; Dave Mackay 12:27; [Andertons walkthrough](https://www.youtube.com/watch?v=-olO1CEEjtY) chapter "Unison" 40:02 (from search, page not re-read) | **No.** Nothing found steps Unison 0 to 3 on one dry wave. Bonedo's `07_NordStage4_Unison.wav` was fetched; its unison section (piano or synth) is not confirmed |
| 96r4, Drive 0 against 3 | Dave Mackay 21:37 ("I can drive that if I want") | **No.** No A/B found |
| xndm, sample against a tuner | [Bonners factory presets, no talking](https://www.youtube.com/watch?v=P0B4F4Az3aw): long sustains in the chapters "Attack Strings" (from 12:35), "4 Warm Syn Brass" (from 13:46), "4 Pop Brass SFZ" (from 15:23) | **Candidate.** Not checked that these programs use Samples, and chords with detune limit the pitch reading |
| lvc1, absolute level | [DSoundman, beginners guide](https://www.youtube.com/watch?v=9OQdETpuIE8) 1:27 to 4:23: says master about 7/8, outputs 1 and 2 into a Focusrite 8i6, Pro Tools, no processing, about -10 dB in the DAW | **No.** Interface input gain is not stated, so no dBu. The file's peak is +0.4 dBFS (lossy, with speech) |
| lla5, crystals | Section below | **Partial**, low confidence |

Every Bonedo WAV peaks at -0.30 dBFS: they are normalised and carry **no absolute level**.

## Other long sustains

Times in seconds are the length without a new onset. Instrument not identified.

| Source | Where |
|---|---|
| Kraft Music `M9NXOJsOXsw` | 1:17 (22 s), 10:51 (20 s, steady) |
| Bonners `P0B4F4Az3aw` | 0:17 (28 s), 11:55 (28 s), 14:17 (37 s) |
| [ProAudioStar, sound only](https://www.youtube.com/watch?v=LAxm1t2IED4) | 11:00 (27 s), 24:20 (25 s) |
| [MeX, no talking](https://www.youtube.com/watch?v=LMRJNCvCUtM) | 6:30 (47 s), 13:56 (20 s) |

## Board photos

The six photos the owner shared again on 2026-12-26 are byte-identical to files in `.reference/mainboard/` (SHA-256), so they are not new. [mainboard-photo-analysis](mainboard-photo-analysis.md) does not mention the clock parts:

| Part | Where | Reading |
|---|---|---|
| `Y1`, Stage 4, metal can near the `AM1705` | `658772516_*.webp`, about pixel 515, 1340 | Two marking lines about 30 px wide. The top line **looks like `24.00x`**. EMPIRICAL, low confidence: read by eye at the limit of the photo, and 24 MHz was the expected answer |
| `Y1`, `Y2`, Stage 3 | `others/nord-stage-3.jpeg` (2268x4032) | Markings visible, not readable |
| `U53` to `U55`, Stage 3 | same | No marking visible |

The [Syntaur Stage 4 HA88 board](https://syntaur.com/shop/circuit-boards/main-board-nord-stage-4-ha88) (part 60362) has one product photo of 1000x418, too small for crystal markings.

## Implications

- The 24 MHz input that [arm-tick-timers](arm-tick-timers.md) marks `ASSUMED` for the board clock gets weak support. The tag does not change.
- The audio clock crystal is still unread. A sharp close-up of `Y1` and `Y2` from a repair shop would settle both.

## Follow-ups

1. Compare the Bonedo Spring Reverb WAV with a render of the closest factory program.
2. Check which of the three Bonners programs use Samples; if one does, measure its pitch.
3. Ask the owner of a repair photo (or a repair shop) for a close-up of `Y1` and `Y2`.

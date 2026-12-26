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

## Second pass: marketplaces, a repair post and the two clocks (2026-12-26)

### Photos

| Source | What it shows | Use for `ns4-lla5` |
|---|---|---|
| [r/nordkeyboards, "Fixed my dead Stage 3 mainboard"](https://www.reddit.com/r/nordkeyboards/comments/1j6utsx/fixed_my_dead_stage_3_mainboard/), 5 photos, 4080x3072 | Stage 3 board (not Stage 4): `AM1705DPTP4`, two `ADSP-21489 KSWZ-4B`, SDRAM `48LC16M16A2 -6A`, `Y1` next to `U1` | No. `Y1` carries engraved text, but the digits do not resolve, also after deskew and sharpening. No value is recorded |
| Yahoo Auctions Japan and Mercari Japan searches for broken Nord Stage units and boards | Only first generation Stage and Electro junk units | No |
| Mercado Livre and eBay, web search | No listing returned | No. Not an exhaustive search of either site |

### Clock checks on real recordings

| Check | Method | Result | Tag |
|---|---|---|---|
| Audio clock against A440 | Bonedo Stage 4 WAVs, 65,536-point FFT, spectral peaks 180 to 1500 Hz, weighted median offset from the nearest equal tempered note | White Grand -0.61, Velvet Grand -0.15, Felt Piano +1.21, Unison +0.48, Melody Pad +0.36, Spring Reverb -0.38 cent. Interquartile range about 4 cent on the pianos and up to 16 cent on layered programs. 3 Layer (-7.8 cent, range -20 to +16) is too spread to use | EMPIRICAL |
| ARM tick against wall time | Fifth autocorrelation peak of each of the four windows in [data/arp-video-onsets.json](data/arp-video-onsets.json), divided by 5 | 149.97 ms per step against 150 ms expected at 100 BPM (-0.02 %) | EMPIRICAL |

What this bounds: the pitch result agrees with `F = 43,402.34 Hz` to within about 1 cent (0.06 %), so a different nominal crystal (percent level) is excluded. It does not reach the 0.1 cent that `ns4-lla5` asks for: programs carry their own tuning and detune. Neither check identifies the crystal marking.

The owner reads the upright crop of `Y1` in the Reddit photo (text along the long side, pin 1 dot lower left) as `24.0084`. Only the leading `24.00` is compatible with a catalog crystal value; the characters after it are not reliable at this resolution. Together with the similar `24.00x` reading on the Stage 4 photo, this points to a 24 MHz ARM crystal (the value the code assumes). Tag: EMPIRICAL, low confidence. `Y2` stays unread.

## Third pass: more repair sources (2026-12-26)

Recorded so the same searches are not repeated. No crystal marking was read in this pass.

| Source | What was checked | Result |
|---|---|---|
| [semetemo.hatenablog.com, "NORD Stage 3 88" power repair](https://semetemo.hatenablog.com/entry/2025/12/12/003711) (Japanese) | 25 photos on the page, served at up to 1200 px; the `_original` variant tried for 9 board photos returned 403 | `Y1` is too small to read. The author used a digital microscope: a candidate to ask for a close-up |
| Comments of the Reddit Stage 3 repair post | Comment text | No extra photos linked. One commenter swapped the board and might still hold the old one |
| YouTube repair and teardown videos | `T_5uNFGEHCI`, `Bv8-ag2jpHQ`, `p6Us-UDFGHM`, `yanH1_pL7Mg`, `ciT-7rBvZn4`, `tIC8tp8XJeA`; frames picked by board colour and OCR, local only, not reviewed by eye | OCR read no `Y1` or `Y2` marking. `yanH1_pL7Mg` reads as a Nord Piano 3 board. `H8xBcC-PQzY`, `6mvRtPoeQws`, `qHuBKdGXi-Y` returned 403 and were not analysed |
| Web and image search for Electro 6, Piano 5, Wave 2 and Lead A1 boards, and German, Russian and Chinese wording | Search results | No new board photo |
| Fusion of three Reddit views of `Y1` plus Richardson-Lucy deconvolution | Local test | Two views did not align; no gain in legibility |

Not covered: Facebook groups (login), the Nord User Forum (bars automated agents), and direct requests to the repair authors, which is the most promising route.

### Photo links

Links only; no image is stored in the repository. All show a Stage 3 board, not a Stage 4.

| Source | Link | Shows |
|---|---|---|
| Reddit | [j3w0wo7c1kne1.jpg](https://i.redd.it/j3w0wo7c1kne1.jpg) (4080x3072) | Processor removed, the sharpest `Y1` |
| Reddit | [rpgjgb192kne1.jpg](https://i.redd.it/rpgjgb192kne1.jpg) (3072x4080) | `AM1705` being placed |
| Reddit | [2rs8uol72kne1.jpg](https://i.redd.it/2rs8uol72kne1.jpg) (3072x4080) | Processor area with `Y1` |
| Reddit | [xfhq7ej92kne1.jpg](https://i.redd.it/xfhq7ej92kne1.jpg) (4080x3072) | Processor pins |
| Reddit | [o8dq1kba2kne1.jpg](https://i.redd.it/o8dq1kba2kne1.jpg) (4080x3072) | Whole board section |
| Hatena blog | [20251212002045.jpg](https://cdn-ak.f.st-hatena.com/images/fotolife/s/semetemo/20251212/20251212002045.jpg) (1200x900) | Board with the processor removed |
| Hatena blog | [20251212001631.jpg](https://cdn-ak.f.st-hatena.com/images/fotolife/s/semetemo/20251212/20251212001631.jpg) (900x1200) | Processor area |
| Hatena blog | [20251212000403.jpg](https://cdn-ak.f.st-hatena.com/images/fotolife/s/semetemo/20251212/20251212000403.jpg) (1200x900) | Whole board |

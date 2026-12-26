# Public recordings and board photos for the synth items that still need hardware

- **Checked:** 2026-12-26. Core built from `main` at `2e718910`. No OS update file in this run, so renders use the built-in fallbacks. **The LLE was not run** (s4).
- **Sources (downloaded to a scratch directory outside the repository, never committed, nothing run from them):** listed with links in s2 and s5. YouTube refused downloads from the cloud container ("Sign in to confirm you're not a bot"), so no video was watched or analysed.
- **Question:** is there public material, not used by an earlier note, that closes a hardware box of `ns4-om1b`, `ns4-dxud`, `ns4-96r4`, `ns4-fcg1`, `ns4-pk7d`, `ns4-xndm`, `ns4-hwe8`, `ns4-lla5` or `ns4-cdes`?

No default, constant or engine code changed. Numbers here are `EMPIRICAL`.

## 1. Short answer

**No box is closed.** New hardware material exists, but nothing fetched isolates one parameter. The best leads are YouTube videos the owner has to fetch (s5).

| Bean | New material | Verdict |
|---|---|---|
| `ns4-om1b`, `ns4-dxud` | amazona programs and audio with Unison 1 to 3 | No Unison 0 against N pair on one note: the level cannot be read. Width is already measured ([walkthrough](walkthrough-video-hardware-check.md), [signature banks](signature-bank-demos.md)) |
| `ns4-96r4` | amazona example 6 (one layer with Drive 1), Nord bank programs with Drive 3 | No Drive 0 against 3 pair, always mixed with other layers |
| `ns4-pk7d` | amazona example 6 | Lead plucks over a drone from 15 s, but Drive 1 cannot be separated (s3.2) |
| `ns4-hwe8` | "Jeagarn On The Road" demo | A dry arpeggio, but it does not test the gate (s3.1) |
| `ns4-xndm` | none usable | No dry, long sample note alone was found. The demos checked that have a sample layer also carry other layers or modulation |
| `ns4-fcg1` | none | The box needs the 17 clips on the owner's computer |
| `ns4-lla5`, `ns4-cdes` | Stage 3 board photos at high resolution | Not Stage 4, and no crystal frequency could be read (s3.3) |

## 2. Sources fetched

| Source | Content | Limits |
|---|---|---|
| [amazona.de sound design part 1](https://www.amazona.de/sounddesign-am-nord-stage-4-teil-1/), [part 2](https://www.amazona.de/sounddesign-am-nord-stage-4-teil-2/) | 8 MP3 hardware examples (1.7 to 5 min) and **their 8 `.ns4p` files** (two zips), settings described in German. Not used before | Played by hand, several layers and sections, effects on, unknown processing |
| [bonedo.de test](https://www.bonedo.de/artikel/clavia-nord-stage-4-test/) | 18 WAVs at 44.1 kHz, among them `14_Arp_PolyPattern` and `15_Arp_Gate` | No program or settings. Gate mode gates a held sound, not the arpeggio note length |
| [Nord signature sound banks](https://www.nordkeyboards.com/sounds/signature-sound-banks/) | The programs of the nine Stage 4 bundles (287, read by HTTP range, samples not downloaded) and the demos "Jeagarn On The Road", "Flagships Bizz", "The Getaway", "Noirbed" | The banks were used before; the arpeggio demos were not analysed |

## 3. What was looked at

### 3.1 Arpeggio gate ("Jeagarn On The Road")

Program: one synth layer (sine, octave -1, LP24, Drive 3, pitch envelope, arpeggiator on Master Clock, amp release 17 ms), no delay or reverb. The first 4 s of the demo are that layer's repeated hit, one every 0.50 s.

| Check | Result |
|---|---|
| Recording | the level never falls to silence between hits |
| Core, one key (note 43, chosen to match the 48 Hz tail) | same: 0.50 s hits, no silence |
| Core against core with `--no-arp-gate` | difference 4.6 % of the RMS (-27 dB) |

The gate setting barely changes this render, so the MP3 cannot confirm or refute E = 2/3 step. Why the sound stays continuous after the note-off was not traced.

A clip that would work: a sustained saw, amp sustain full, release at minimum, plain arpeggio at a low rate, no effects. Then the sounding share of the step is read directly.

### 3.2 Filter Drive (amazona example 6)

The program's layer C is a sub-oscillator saw through the Moog low pass with Drive 1, Unison 2, reverb. The audio has a drone from 1 s and lead plucks from 15 s.

- Core, whole program, one held key, `--synth-filter-drive` against default: no change at keys 48 and 60; at key 72 about +1 dB in all four bands (20 Hz to 12 kHz).
- A 1 dB level step on one layer of a played mix, at unknown velocity, cannot be read from the recording.
- A saw already has strong even harmonics, which would hide the ones Drive adds (inference, not measured).

`ns4-pk7d` still has only the forum recording of [the pluck note](synth-pluck-hardware-vs-lle-drive-envelope.md), also Drive 1.

### 3.3 Board photos

| Source | Board | Seen |
|---|---|---|
| [reddit: Stage 3 mainboard repair](https://www.reddit.com/r/nordkeyboards/comments/1j6utsx/fixed_my_dead_stage_3_mainboard/) (5 photos, about 4000 px) | Stage 3 | ADSP-21489 and SDRAM markings legible. `Y1`, beside the ARM, is a marked crystal; the digits are not reliably readable. `U44` and `U47` are inductors |
| [detati.com board swap photo](https://clients.detati.com/NS3_main_Board_Swap/01._Old_Board.jpeg) | `Moderkort NS3 1.21` | `Y1`, `Y2` present, unreadable at 2268 x 4032 |

Stage 3 parts would in any case only be a hint for Stage 4 (`CLKIN` stays `ASSUMED`).

## 4. Why the LLE was not run

The LLE answers what the firmware does. Here the open step is hearing the firmware's behaviour in a hardware signal, and none of the candidates above isolates it. An LLE render would add no hardware evidence.

## 5. Links for the owner (not fetched)

Titles and lengths come from a YouTube search; the videos were not watched, so what they show is a guess from the title.

| Video | Length | Could serve | Look for |
|---|---:|---|---|
| [DSoundman: Arpeggiator Pattern Mode](https://www.youtube.com/watch?v=35FFJejdTss) | 16:42 | `hwe8` | a dry pattern with visible rate and gate |
| [nordkeyboards: J3PO, Arpeggiator and Gate](https://www.youtube.com/watch?v=Ob1fQ3La4c4) | 5:33 | `hwe8` | factory patches, so the program is known |
| [DSoundman: SAMPLES mode in the Synth](https://www.youtube.com/watch?v=k2ptJvVI3T4) | 7:18 | `xndm` | a held sample with effects off |
| [Kraft Music: Advanced Tutorial](https://www.youtube.com/watch?v=Ghwf4ygPR4o&t=798s) | 32:42 | `om1b`, `dxud` | chapter "Using unison" (13:18) and the synth section (15:38) |
| [nordkeyboards: Tutorials ft. Dave Mackay](https://www.youtube.com/watch?v=mPWD8UNqJ5o) | 49:17 | `om1b`, `dxud`, `96r4` | Unison or Drive turned on a held note |
| [Andre Bernier: Making a Nord sound like a Moog](https://www.youtube.com/watch?v=zxrACk9UaAo) | 18:15 | `96r4` | Drive steps on one note; model not checked |
| [Nord Stage 4 synth section overview](https://www.youtube.com/watch?v=2FWUpmJY2Vk) | 11:15 | `om1b`, `96r4` | panel and OLED visible |

Board photo lead: a [Facebook group post asking for Stage 4 motherboard photos](https://www.facebook.com/groups/5606025999523387/posts/28474284435604219/) has an attached image (needs a browser; not checked).

Forum threads that search engines show (not fetched): [t=23112](https://www.norduserforum.com/viewtopic.php?t=23112) (which DSP inside), [t=23477](https://www.norduserforum.com/viewtopic.php?t=23477&start=20) (Stage 3 board swap).

## Implications

- Public demos almost never hold one parameter still while changing another. The remaining boxes need a purpose-made capture: ask a Stage 4 owner to record the short sweeps of [synth-hardware-sweep-plan](synth-hardware-sweep-plan.md), plus Drive 0 and 3 and one dry arpeggio.
- The boxes that read "recorded as not available" can be closed on that wording if the owner accepts this search, together with the earlier ones.

## Follow-ups

- Owner: fetch the videos of s5 (first the two arpeggio ones and the samples one).
- Use the amazona program and audio pairs for general synth checks: eight hardware programs not seen before.
- Trace why the "Jeagarn On The Road" layer stays audible after the arpeggio note-off (core and LLE).

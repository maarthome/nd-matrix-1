# Inventory of the recordings the research notes use

- **Checked:** 2026-12-27.
- **Sources:** every Markdown note in `docs/research/`; public downloads from nordkeyboards.com, bonedo.de and amazona.de into a scratch directory outside the repository (never committed, nothing run from them).
- **Question:** which recordings does the project use, where does each come from, what was it used for, and can it be checked again?

Data: [file list with size and SHA-256](data/recording-inventory-files.csv), [video, forum and SoundCloud links with the notes that cite them](data/recording-inventory-links.csv). Tool: [`tools/recording_inventory.py`](../../tools/recording_inventory.py).

```text
python tools/recording_inventory.py links docs/research                 # the links CSV
python tools/recording_inventory.py files LIST.tsv                      # set, page, url, path
python tools/recording_inventory.py verify docs/research/data/recording-inventory-files.csv DIR
```

**Not covered:** the owner's shared Drive folder was not listed for this note. Files that exist only there, or on the owner's computer, are not hashed here.

A checksum here is of the file the vendor or publisher served on 2026-12-26 or 27. It does not prove that an earlier note measured the same bytes, except where that note recorded its own checksum.

## 1. Public files, hashed

| Set | Files | Where | Used for | Notes |
|---|---:|---|---|---|
| `piano-library` | 137 | Nord Piano Library pages | Held notes, key-off, pedal events, harpsichord | [web-recordings-piano-fx](web-recordings-piano-fx.md), [library-demos-harpsichord-pedal](library-demos-harpsichord-pedal.md) |
| `signature-bank` | 95 | Nord signature sound bank pages | Core against LLE, reverb tails, pedal events | [signature-bank-demos](signature-bank-demos.md), [piano-pedal-noise-compare](piano-pedal-noise-compare.md), [web-recordings-piano-fx](web-recordings-piano-fx.md) |
| `collection` | 212 | Nord sound collection pages | Sample and electric piano comparisons | [collection-demos](collection-demos.md), [ep-classics-demos](ep-classics-demos.md), [swing-mellotron-demos](swing-mellotron-demos.md), [web-recordings-piano-fx](web-recordings-piano-fx.md) |
| `bonedo` | 36 | [Bonedo review](https://www.bonedo.de/artikel/clavia-nord-stage-4-test/) | Looked for reverb and level material | [more-recordings](more-recordings.md), [synth-recordings-web-hunt](synth-recordings-web-hunt.md) |
| `amazona` | 13 | Amazona sound design [part 1](https://www.amazona.de/sounddesign-am-nord-stage-4-teil-1/), [part 2](https://www.amazona.de/sounddesign-am-nord-stage-4-teil-2/) | Synth Unison and Drive candidates | [synth-recordings-web-hunt](synth-recordings-web-hunt.md) |

A set lists every demo file of its pages that was fetched, which can be more than a note measured.

## 2. Videos

The links CSV lists each video with the notes that cite it. **None is hashed here:** YouTube refuses downloads from the cloud container. Copies that earlier sessions analysed sat in git-ignored `.reference/` directories on the owner's computer; [ref-video-z0uqu](ref-video-z0uqu.md) records sizes for one of them. Some ids are search leads that no note measured.

## 3. Files supplied by the owner from a user forum

| Material | Source | Bytes | SHA-256 | Note |
|---|---|---:|---|---|
| `A_Thousand_Miles.mp3` | forum thread t=24443 | 472,576 | `a8d348ce9783930ee2ee3dbfe6992039803817dd750392e158c0c6486f51bd22` | [forum-two-grands-reverb-smp](forum-two-grands-reverb-smp.md) |
| `A_Thousand_Miles.ns4p` | forum thread t=24443 | 868 | `0286df34ec1400fcdb9236f43ae945b8dadc0dcdb8db2ddd0d8826d08df4948a` | same |
| `Man_in_the_mirror.wav` | forum thread t=27487 | 6,525,230 | `ec0d12fe3a7babd013257778b0070930fe8f3d72e6879e795e147d5ffd14ccef` | same |
| `Man_mirror.ns4p` | forum thread t=27487 | 868 | `d9d0e7a15e6eed76a68398ec12fb23ba5a160f043bddd0ad61944dd85f837ecc` | same |
| `IMG_0158.mov`, `Clav_Key_Off.mp3` | forum threads t=24421 and t=5278 | recorded in [recording-sources-pedal-harpsichord](recording-sources-pedal-harpsichord.md) | recorded there | same |
| Programs and recordings of threads 26947, 26877, 24461, 24350 | forum | not hashed here | | [forum-threads-26947-26877-24461-24350-hardware](forum-threads-26947-26877-24461-24350-hardware.md) |
| Unison and filter pairs | forum threads 26468, 26465 and others named in the note | not hashed here | | [forum-synth-pairs-law-hall-unison](forum-synth-pairs-law-hall-unison.md) |
| Organ preset and MP3 | forum thread t=23897 | not hashed here | | [organ-forum-b3-c2-hardware](organ-forum-b3-c2-hardware.md) |
| "Solid ground", "Too young", "Hungry like the wolf", "wanna dance" | links in [forum-posts](forum-posts.md) | not hashed here | | the notes named there |

Forum pages were not opened by an agent (the forum's robots rules).

## 4. Source not recorded

The note gives no public link for these. Only the owner can say where they came from.

| Material | Note |
|---|---|
| `Piano-Strings` and `Fix You` programs and mp3 | [hw-clips-piano-strings-organ](hw-clips-piano-strings-organ.md) |
| `Somebody told Ld`, `Ohne dich` programs and mp3 | [forum-lead-pad-hardware-vs-models](forum-lead-pad-hardware-vs-models.md) |
| `Resonance` and `Hey Brother` programs and mp3 | [forum-resonance-hey-brother-hardware](forum-resonance-hey-brother-hardware.md) |
| Three programs and four mp3 | [forum-three-programs-hardware-vs-models](forum-three-programs-hardware-vs-models.md) |
| Chorus comparison video (`chorus-nord-vs-ultimate-pianos2`) | [fx-chorus-hw-clip](fx-chorus-hw-clip.md) |

## 5. What is still missing, per open bean

As the beans stood on 2026-12-27.

| Bean | Missing recording |
|---|---|
| `ns4-zf7l` | One piano key held 10 s or more, dry, and its release |
| `ns4-vkfv` | Stage and Hall reverb alone on a known program, one chord released |
| `ns4-i0c8` | One note at four known velocities, line outputs (no USB audio) |
| `ns4-lvc1` | Organ, piano and synth at a known fader and master position through a calibrated interface; key click |
| `ns4-pdnr` | Sustain pedal down and up with no notes, line outputs, and the `.npdl` file name |
| `ns4-om1b`, `ns4-dxud` | One dry wave at Unison 0, 1, 2, 3 |
| `ns4-96r4` | The same note at Drive 0 and 3 |
| `ns4-xndm` | A long dry sample note to hold against a tuner |
| `ns4-hwe8` | A dry arpeggio that shows the gate against its step |
| `ns4-lla5`, `ns4-cdes` | A clock measurement or a board photo with readable crystals |
| `ns4-fcg1` | The 17 clips on the owner's computer |
| `ns4-pk7d` | A dry pluck with Drive on a known program |

`ns4-zyx9` and `ns4-strr` are archived.

## 6. Unchecked leads

From a search by the orchestrator session on 2026-12-27: captions only were read, no audio was heard and nothing was downloaded. **This note's author did not open any of them.** Times and contents are as reported.

| YouTube | Time | Reported content | Could serve |
|---|---|---|---|
| [NHSKScLaIco](https://www.youtube.com/watch?v=NHSKScLaIco) | 3:47 to 4:49; 3:04 to 3:22 | Pedal noise on and off, pedal hits with no notes; half damping | `ns4-pdnr` |
| [zxrACk9UaAo](https://www.youtube.com/watch?v=zxrACk9UaAo) | 6:00 to 6:53 | Saw with filter Drive off, 1, 2 | `ns4-96r4` (no Drive 3) |
| [mPWD8UNqJ5o](https://www.youtube.com/watch?v=mPWD8UNqJ5o) | 28:55 to 31:10; 7:49, 8:35, 9:18 | Likely a dry arpeggio; reverbs, layered | `ns4-hwe8`, `ns4-vkfv` |
| [8JOw8DusL10](https://www.youtube.com/watch?v=8JOw8DusL10) | 34:17 to 34:44 | B3 percussion on and off | organ |
| [ehYv0L3j82U](https://www.youtube.com/watch?v=ehYv0L3j82U) | 0:52 to 1:50 | Percussion level | organ |
| [Ghwf4ygPR4o](https://www.youtube.com/watch?v=Ghwf4ygPR4o) | 16:56 to 17:09 | Synth Unison off and on | `ns4-om1b`, `ns4-dxud` |
| [k2ptJvVI3T4](https://www.youtube.com/watch?v=k2ptJvVI3T4) | 2:22 to 3:09 | Samples one at a time | `ns4-xndm` |
| [Svl5F0igVZw](https://www.youtube.com/watch?v=Svl5F0igVZw) | 86 minutes | Factory library demo, may hold long notes | `ns4-zf7l` |
| [UU6j5o3YfaA](https://www.youtube.com/watch?v=UU6j5o3YfaA) | about 12:08 | Level, no input gain stated | `ns4-lvc1` |
| [ah-6_ENgfpc](https://www.youtube.com/watch?v=ah-6_ENgfpc) | not given | Reverbs on an Electro 6 (another model) | `ns4-vkfv` |

Forum posts on output level, links only, not opened: [t=14366](https://www.norduserforum.com/viewtopic.php?t=14366), [t=10552](https://www.norduserforum.com/viewtopic.php?t=10552), [p=181604](https://www.norduserforum.com/viewtopic.php?p=181604).

The same search reports nothing public for: absolute level, a piano note of 10 s, a Unison 0 to 3 ladder, Drive 3, every reverb tail alone, and the Vox attack.

## Implications

- Public files can be fetched again and checked against the CSV.
- Videos and forum files depend on the owner's copies. A note that uses one should record its size and SHA-256 when it is measured.

## Follow-ups

1. List the owner's Drive folder and match its files by SHA-256 to this inventory, once the owner approves that in the session that does it.
2. The owner fills in the sources of section 4.

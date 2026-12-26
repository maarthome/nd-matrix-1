# Swing! and Mellotron collection demos: no Stage 4 programs to compare

- **Checked:** 2026-12-26.
- **Sources (downloaded to a directory outside the repository, never committed, nothing run from it):**
  - The four collection pages under `https://www.nordkeyboards.com/sounds/sound-collections/`: `swing/`, `mellotron/`, `mellotron-rhytm-fills-collection/`, `mellotron-artist-collection/`.
  - The Nord Stage 4 download of each page (`/wt/api/main/v1/download/sample_instruments/20/collection/<id>/`), deleted after listing.
  - Download approved by the repository owner.
- **Question:** as in [ep-classics-demos](ep-classics-demos.md), what differs between each demo, the core and the LLE?

## 1. Result

**No comparison was made.** None of the four Stage 4 downloads holds a program. They hold sample instruments only, so there is no program to render for any demo. Core, LLE and `tools/score.py` were not run, and nothing here says anything about how either model sounds.

| Collection | `<id>` | Zip bytes | `.nsmp4` | Programs (`.ns4p`, `.ns4pbundle`, other) | Demo MP3s linked on the page |
|---|---:|---:|---:|---:|---:|
| Swing! | 360 | 135,477,208 | 14 | 0 | 14 |
| Mellotron Essential | 356 | 385,453,378 | 63 | 0 | 63 |
| Mellotron Rhythm Fills | 1702 | 330,407,532 | 29 | 0 | 29 |
| Mellotron Artist | 1700 | 121,901,514 | 19 | 0 | 19 |

- Each zip holds only the `.nsmp4` files counted above (listed with Python `zipfile`).
- The linked MP3s are previews of single sample instruments (one per `.nsmp4` by count), not demos of programs. They were **not downloaded**: without programs they are outside the stop rule of this task.
- EP Classics differs: its Stage 4 download is an `.ns4pbundle` with 64 programs.

## Implications

- These four collections cannot be used for program level comparisons.
- No constant, spec or decision changed.

## Follow-ups

- Possible, not done, and it needs the owner's approval for the MP3s: play each `.nsmp4` through one plain sample program and compare with its preview. It could show gross sample decode or mapping faults (pitch, loop, level over time). The preview's program settings, notes and velocities are unknown, so it could not judge filters, envelopes or effects.

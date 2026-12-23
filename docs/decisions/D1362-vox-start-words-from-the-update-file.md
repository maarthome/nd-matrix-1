### D1362. The Vox start words are read from the OS update file; without it the Vox model plays the float path

- **Status:** proposed 2026-12-23
- **Decided by:** pending (the repo owner)
- **Context:** `organ/vox_image.rs` (class B, D128) held 169 words of the PNO image. The Vox bank is the model default since D292, so a user without the file hears a change.
- **Decision:** `organ/vox_data.rs` reads the words from the user's file when an organ layer is built. Without a file the Vox model resolves to the `legacy_vox` float path.
- **Why:** With the file the render is byte identical and no firmware word stays in this module. The float path is the fallback Farfisa and B3 Bass already use.
- **Alternatives:** Keep the 84 oscillator bank with made-up phases (closer sound, up to 4.71 dB per partial per [organ-vox-start-state](../research/organ-vox-start-state.md), but the gains, base, polynomial and ladder words would stay tracked). Keep the table until the first-run file step exists (D1161).
- **Impact:** Without the file a C major chord is 11.1 dB louder RMS than before, with a different timbre. [organ-engine](../specs/organ-engine.md) 3.1.7, `tools/fw-derived-baseline.txt` shrinks by one.

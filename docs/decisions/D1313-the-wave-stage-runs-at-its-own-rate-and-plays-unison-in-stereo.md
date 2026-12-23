### D1313. The WAVE stage runs at its own rate and plays Unison in stereo

- **Status:** accepted 2026-12-23.
- **Decided by:** task from the repository owner (the FM and WAVE ports against the LLE).
- **Context:** The port stepped stage `0x1247B6` once per host sample and kept only lane x. Against the LLE voice record it added sidebands (975 and 2,025 Hz at MIDI 60 on 48 kHz) and played every Unison setting in mono; the record is stereo with `rms(L - R) / rms(L)` of 0.6 to 0.9.
- **Decision:** `wave_bank_sample` runs the stage at `2 x F_SY` and interpolates to the host rate. It returns both lanes, with the lane y weights `P[-15, -14, -11, -10]` in `WaveWords`. Unison 0 keeps the mono path.
- **Why:** The hold and the output biquads belong to the stage rate. The lane y words were already in the LLE capture. Per-layer numbers: [fm-wave-lle-compare](../research/fm-wave-lle-compare.md).
- **Alternatives:** Redesign the biquads for the host rate (rejected: not the firmware's filter). Anti-alias before resampling (not done: no measured need).
- **Impact:** **Audible without a new flag wherever the WAVE bank is already on** (D127, D1259a: an OS update file in `NS4_WAVE_TABLES`): less noise, and Unison layers become stereo. Without the file nothing changes. Twice the stage cost per WAVE voice at 48 kHz.

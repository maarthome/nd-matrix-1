### D1674. The LLE block output converts as the DAC word and resamples with its own filter

- **Status:** accepted
- **Decided by:** Claude (package W13 session)
- **Context:** `LleEngine` produced unclipped floats at 43,402.34 Hz with half the DAC fraction. A live backend needs host-rate blocks (`ns4-lle5`, `ns4-lla8`).
- **Decision:** `LleEngine::process_block` applies the verified DAC word (`clip(2x, 0.999)`) and then a Kaiser-windowed sinc resampler with an exact rational position. The offline `host()` buffer and `digest()` stay as they were. The analog stage and the master level word are not modelled here.
- **Why:** The conversion is verified from the FX image, and applying it only to the new path keeps every existing pin. An exact rational ratio never drifts.
- **Alternatives:** Resample in the plugin (every other host of the engine would repeat it). Convert in `host()` (moves all offline pins). Linear interpolation (images well above -80 dB).
- **Impact:** Block output is 6 dB louder than `host()` for the same signal and clips at 0.999.

### D1757. The harpsichord touch is the default and the key-up takes the firmware's harpsichord selector

- **Status:** proposed 2026-12-26 (decided when pull request 1757 is merged). Supersedes D1496 and the harpsichord half of D1403.
- **Decided by:** the owner's rule, "pode ligar tudo q estiver validado" (turn on everything that is validated), relayed by the orchestrating session after the owner asked whether French Harpsi is validated against firmware and hardware. The merge applies it.
- **Context:** D1496 kept `--firmware-piano-harpsichord-touch` opt-in for two unverified parts: the class 7 link of `P[0x44]` and the key-up level. Both are now read from the ARM ([piano-harpsichord](../research/piano-harpsichord.md)).
- **Decision:** `firmware_harpsichord_touch` on by default, `--legacy-piano-harpsichord-touch` opts out (in `--legacy-all`). The same flag governs how the default key-up law picks a harpsichord's key-up record (the ARM's selector when on), so the opt-out renders as before.
- **Why:** the loader stores `class == 7`, the key-up level is not shifted, the selector matches 21 ARM records and words, and against the LLE the French Harpsichord gap is +6.5 dB at five velocities (switch off: -13.6 to +6.5 dB).
- **Alternatives:** keep opt-in (rejected: nothing shaping the sound is left `ASSUMED`); a second switch for the key-up selector (rejected: one flag restores the previous harpsichord sound).
- **Impact:** harpsichord programs change level with the velocity, and their release sample is the ARM's. Validated against firmware and LLE, not against a hardware recording.

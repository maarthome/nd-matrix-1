# Piano Dyn Comp and Soft Release in the ARM

- **Checked date:** 2026-12-23.
- **Sources (local, never committed):** OS v1.66 ARM image under the unicorn harness, the 38 `.npno` files of the v1.66 factory bank. Nothing was checked on hardware.
- **Question (OQ73, bean `ns4-pn7u`):** how does the firmware gate Dyn Comp and Soft Release, and what does Soft Release do on electric pianos?

Tags: VERIFIED = reproduced by a committed command. EMPIRICAL = read from the listing, measured indirectly, or run with a one-off script that is not committed. ASSUMED = no evidence.

## 1. The earlier "Dyn Comp sends nothing" result was a harness error (VERIFIED)

The edit dispatcher `0xC00CC4F0` takes Q16.16 and rounds `(v + 0x8000) >> 16`. The probe passed the raw 0..=3, so every listener read 0. `tools/arm_piano_dyncomp.py` now passes `v << 16`; on Velvet Grand, Dyn Comp 3 then changes level words at note-on (9 differing values against 7 of run noise).

The "silent" rows for `kAcoustic` and `kDynComp` in [piano-dsp-path](piano-dsp-path.md) come from the same style of run and should not be relied on. They were not re-run here. D450 rested on the old result.

Piano listener `0xC011A87C`: `0x157` kAcoustic sets `core+0x360` (Soft Release, values 2 and 3) and `core+0x352` (String Res, values 1 and 3); `0x15E` kDynComp sets `core+0x20`.

## 2. Dyn Comp

| Item | Result | Tag |
|---|---|---|
| Gate | Off with no sound, with a library version below 6, or on class 7 (Harpsichord). Clavinet (class 4) takes it | EMPIRICAL (forced version 5 and French Harpsichord in one-off runs; the compare is read from the listing) |
| Version | Loader code for word `0x464` is 6. All factory files carry `0x464` at file offsets `0x30`, `0x42` and `0x648`; which one the loader reads is not traced | EMPIRICAL |
| Law (routine `0xC00AA63C`) | `X = clamp(b + (((128 - a) * T) >> 7), 0, 249)`, `(a, b)` = Off (19, 0), 1 (38, 5), 2 (57, 10), 3 (76, 15) | EMPIRICAL, 52 of 52 level calls (Velvet Grand note 60); same pairs for 38 sounds |
| Effect | Level only; stroke records and rate words do not change. Dyn Comp 3 is about +7.6 dB at velocity 40 and -3.0 dB at velocity 127 | EMPIRICAL |

`X` at velocities 10, 40, 64, 90, 110, 127: Off 151, 100, 66, 34, 11, 0. Dyn Comp 1: 130, 87, 59, 33, 14, 5. 2: 108, 75, 53, 32, 17, 10. 3: 87, 62, 46, 31, 20, 15.

## 3. Soft Release

It acts only when file byte `0x43C` is 1. That byte is 0 on Bright Grand Sml, Studio Grand 2 Med, Black Upright Med, Romantic Upright Med and the three harpsichords. Clavinet D6 has it set but its data is the same both ways.

| File offset | Meaning |
|---|---|
| `0x43C` | 1 = the sound has Soft Release data |
| `0x4C8` | release type: 0 exponential, 1 timed ramp, 2 shaped |
| `0x238 + key` | release code per key |
| `0x2B8 + note`, `0x5CE + note` | key-up level byte, normal and Soft Release |
| stroke record `+0x72`, `+0x73` | release code, normal and Soft Release |

- **Electric pianos (EMPIRICAL):** the release time does not change. The key-up sample gets quieter. All 11 Electric sounds are shaped type, with identical release words off and on; the only extra message difference on EP1 and Wurlitzer 1 is the key-up level word.
- **Key-up level (EMPIRICAL formula):** `F15 = level_q23(max(0, rec[0x5E] + 10 - 2 b))`, 144 of 144 words with the record the ARM used. Note 60, velocity 90, off to on: EP1 -13.8 dB, Wurlitzer 1 -4.7 dB, Velvet Grand -5.7 dB, Bright Grand Sml 0.
- **Exponential release (EMPIRICAL):** the time constant is `44 ms * 2^((code - 46) / 6)` within 1.1 % for codes 20..=70. Classes 1, 2, 3, 5 and 6 take the normal code from record `+0x72`, others from the per-key table (the latter EMPIRICAL). Most acoustics roughly double (Velvet Grand note 60: 46 to 52, 44 to 88 ms).
- **Timed ramp** (DX RubbaTines, DX7, DigiGrand 2, EGrand 3, one Italian harpsichord): with Soft Release it becomes exponential.
- **Shaped** (EP, Wurlitzer, Clavinet): a short S-shaped fall (EP1 note 60: -20 dB in 11 ms). The engine does not model it.

All times assume an SMP update rate of 43,402.34 / 2 Hz (ASSUMED).

## 4. String Res (not ported here)

The ARM gates the resonance job on file byte `0x54B`: 0 on Clavinet D6, all 11 Electric sounds, DigiGrand 1 and 2, DX RubbaTines, DX7, Hybrid EP, Bright Grand Sml, EGrand 3 Sml, Marimba and Vibraphone (EMPIRICAL, one-off run at the job call). The engine's `--piano-type-gating` rule (Electric or Sml) misses Clavinet D6, DX RubbaTines, DX7, Marimba and Vibraphone.

## 5. Differences from the engine found on the way (open)

1. **Key-up record choice.** At note 60, velocity 90, the ARM plays the key-up sample of EP1 and Bright Grand Sml at full level; `NpnoLevel::key_up` picks another record (0.91 and 0.93). Confirmed with `tools/arm_piano_keyup.py --scenario plain --velocity 90 --skip-spin` for EP1. Velvet Grand agrees at velocities 40, 90 and 127.
2. **String Res moves the key-up record.** With String Res off, Velvet Grand's key-up record offset is 10 to 11 lower at velocities 90 and 127 than with it on. The engine models the String Res on case only.

## Implications

- `--firmware-piano-dyn-comp-law` (`PianoLayer::firmware_dyn_comp_law`) ports section 2. Default off.
- `--firmware-piano-soft-release` (`PianoLayer::firmware_soft_release`) ports the key-up table and, for the engine envelope, the release codes: the ratio of soft to normal time on the engine's 80 ms (the base is ASSUMED). Default off. The `--piano-slew-fw` envelope is not changed by it.
- Reproduce: `cargo test -p nord-core --lib -- npno_level velocity_curve fw_laws` (factory words when the bank is present) and `tools/arm_piano_dyncomp.py live`.

## Follow-ups

- Hardware clip: one v6 grand, soft and hard notes, Dyn Comp off and 3; one EP key release with Soft Release off and on (OQ73).
- The two open differences of section 5.
- Soft Release at a pedal lift and at half pedal (only the plain key release was run).
- Shaped and ramp releases; the shaped table is firmware data and would be loaded at run time (D128).
- The String Res byte of section 4.

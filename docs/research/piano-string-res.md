# String Res in the firmware: the stroke of the extra voice

- **Checked:** 2026-12-23
- **Sources (local, never committed):** OS v1.66 `bank0_CODE.bin` (listed with capstone), the factory backup `.npno` files, the ARM harness (`arm_keydown.build_rig`, `arm_piano_load`). The probe scripts were scratch files, so harness rows are EMPIRICAL unless a committed test checks them.
- **Question:** what does `String Res` do to the piano voices, and where does `Piano String Res Level` act?

## 1. The switch

`Edt_Pno_kAcoustic` (id `0x157`) is handled at `0xC011A9B4`: bit 0 of the value goes to `[core + 0x2C7]` (also `+0x2C8`, `+0x352`), values 2 and 3 set `[core + 0x360]` (VERIFIED, listing). Reading the two bits as String Res and Soft Release is ASSUMED from the order of the panel button.

## 2. What changes

The note-on routine `0xC00AD77C` builds the extra voice of [piano-extra-voices](piano-extra-voices.md) on the path `0xC00AD8D4` when `[core + 0x2C7]` and `[core + 0x2C6]` bit 0 are set and the key has an entry in `[sound + 0x5F13]`; else on `0xC00AD7BC`. `[core + 0x2C6]` read 1 for Velvet Grand and Amber Upright and 0 for Ballad EP1, Wurlitzer 1 and Clavinet D6.

Level calls at velocity 90, extra voice first, Q23:

| Sound, note | `[core + 0x2C7]` = 1 | = 0 |
|---|---|---|
| Velvet 36 | 3567956, 3609414 | 4004896, 3609414 |
| Velvet 60 | 3178688, 3215622 | 3106086, 3215622 |
| Velvet 84 | 2864794, 2864794 | 3252986, 2864794 |
| Amber 60 | 2353973, 2353973 | 2931755, 2353973 |
| Amber 84 | 3290784, 3215622 | 3651353, 3215622 |

- The main voice never changes. The extra voice takes the damper-down stroke with the bit set and a second normal stroke (position `T + 20`) with it clear. VERIFIED: the engine's `NpnoLevel::voices_string_res` reproduces both columns (test `string_res_off_matches_the_firmware_levels`).
- Velvet 100 and Amber 100, Ballad EP1, Wurlitzer 1 and Clavinet D6 (four notes each): the same levels either way. EMPIRICAL (one run).
- `CC64` does not change the choice (EMPIRICAL, Velvet 60; [piano-extra-voices](piano-extra-voices.md) s2 for the pedal).

So the factory default of the engine (damper-down stroke wherever the root has one) is String Res **on**. The engine used the program's String Res only to run 12 invented resonators.

## 3. The level menu

`Piano String Res Level` stores `10^(dB/20) * 2^23` at `0xC0539584` ([piano-pedal-noise-resonance](piano-pedal-noise-resonance.md) s2).

| Finding | Tag |
|---|---|
| No read of `0xC0539584` during a note-on | EMPIRICAL (memory hook, Velvet 60) |
| `0xC00C06D4` sums the positive entries of a list, counts them and scales the result by the layer's word of `0xC0539584` | VERIFIED (listing `0xC00C06D4..0xC00C07B4`) |
| Its callers are `0xC00AE144`, `0xC00AEB0C`, `0xC00AED38` | VERIFIED (branch scan) |
| None of held keys, pedal down, or a silent key struck before a loud one reaches it in the harness | EMPIRICAL |

It looks like the level of a resonance that depends on the held notes (ASSUMED). It is not ported.

## 4. Port

`--firmware-piano-string-res` (`PianoLayer::firmware_string_res`, default off): String Res off removes the damper-down stroke from the extra voice; the 12 modal resonators are silent in both states. `Piano String Res Level` has no effect under the switch. `--firmware-all` does not set it.

## Implications

- With the switch, an A/B of String Res on and off compares the firmware's two stroke choices.

## Follow-ups

1. Find what enters the callers of `0xC00C06D4` (the list at object `+0x58`), then port the level.
2. Whether a DSP adds a sympathetic resonance (`pno-module-chain.md`, `0x121E2B`) was not checked.

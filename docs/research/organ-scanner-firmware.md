# The organ vibrato / chorus scanner of the firmware, per program type

- **Checked:** 2026-12-23
- **Sources (local, never committed):** `target/fw_unpacked/bank0_CODE.bin` / `bank0_SRAM.bin` (OS v1.66; the table block also in v1.68 at `+0x368`), the PNO core 1 image and its `sharc-disasm` listing, `tools/organ_b3_scanner.py`, `sharc-chain`, the ARM boot log `target/bulk/pno_core1.script`. Tracked derived data: output hashes of our own oracle runs, [data/b3-fw-scanner-golden.csv](data/b3-fw-scanner-golden.csv).
- **Question:** does the program's vibrato type (V1 to C3) reach the DSP, and can the B3 stage run it?

## 1. Short answer

Yes. Earlier notes ([arm-bulk-tables](arm-bulk-tables.md) s4, [b3-vibrato-tail](b3-vibrato-tail.md)) concluded that only `DM 0xB44B0 = 0` is sent for every type. That word is the **mute around the change**: the type is applied afterwards by a second routine that those runs did not reach.

| Finding | Tag |
|---|---|
| On a type edit the organ handler (`0xC0120DB0..`) stores the type in the two engine objects of the layer and calls their vibrato switch with 0 (B3: `0xC00C89F4`, writes `DM 0xB44B0 + 0x40 slot = 0`); it then starts a timer of 10 ticks | VERIFIED (listing) |
| The type routine (`0xC00CA950` B3, `0xC00C2CFC` B3 Bass) is a `switch` over `0..5` = V1, C1, V2, C2, V3, C3. It sends 30 words: nine tap indices, a dry gain and four biquad sections | VERIFIED (run in the emulator, `tools/organ_b3_scanner.py arm`: 30 of 30 words equal the table reading for each type) |
| That the timer callback is what calls the type routine | ASSUMED (the boot log holds the type 5 words, so the routine runs on a boot) |
| The two objects differ only in the dry gain of a chorus type: `0x599999` (0.7) for B3, `0x800000` (1.0) for B3 Bass (the object of the Bass harness has the vtable of `0xC00C2CFC`) | VERIFIED (run, both routines) |
| The boot programs record slots 0 and 2 with type 5 (C3) and leaves `DM 0xB44AE = 0` | VERIFIED (boot log) |

## 2. The DSP side (processor `0x121E2B`, record slot 0, parameter block `0xB45CE`)

```text
wet  = sum_{k<9} c_k(t) d[tap_k]          (c at DM 0xC0202, the scanner LFO; d the delay line)
y    = four biquads (wet + gain dry)
m    = smooth(DM 0xB44AE * DM 0xB44B0)    (one pole, 0.99 per call)
out  = dry + m (y - dry)
```

| Words | Content | Source |
|---|---|---|
| `0xB45DE..E6` | nine tap indices per depth, wider apart at each depth (values not stored, D128) | tables `0xC02B05F8 / 061C / 0640` (read at run time) |
| `0xB45DA` | dry gain: 0 for vibrato, 0.7 for chorus | literal of the routine |
| `0xB45BC..D3` | four sections `b0 b1 b2 a1 a2`, two lanes interleaved | tables `0xC02B0538` (chorus) and `0xC02B0598` (vibrato: three identities and one high shelf) |
| `0xB44AE` | vibrato on: `0x3F7FFFFE` | [b3-vibrato-tail](b3-vibrato-tail.md) s4 |
| `0xB44B0` | 1.0, 0 while reprogramming | `0xC00C89F4` |

So `--b3-processor on` has always run the scanner block with the boot's C3 words and the crossfade shut: the stage output is the dry signal, and the layer added the native model on top.

## 3. Port

`organ/b3_scanner.rs`, opt-in `--b3-scanner on` (needs `--b3-processor on` and the OS update file). The layer's `scanner_mode` selects the type; the stage writes the 30 words and the switch, and the native model is skipped. Off is the previous output.

| Check | Result | Tag |
|---|---|---|
| Table reading against the ARM routine, six types | 30 of 30 words equal | VERIFIED |
| Rust machine against `sharc-chain` (chord 60 64 67), off and six types, 2,000 calls each | equal output hashes (`the_scanner_types_are_bit_exact_against_the_oracle_golden`, OS v1.66 and v1.68) | VERIFIED |
| Switch on, program vibrato off | bit identical to switch off | VERIFIED |
| Pitch swing of a held A4 (8 ft), peak to peak | V1 5.2 Hz, V2 9.7 Hz, V3 14.3 Hz | VERIFIED (run); not compared with a recording |

## Implications

- The native scanner (`organ/scanner.rs`: 6.85 Hz, 0.75 / 1.5 / 2.5 ms, 50 % chorus) is not what the B3 firmware does; it stays the default (D22).
- With the switch on, the key click, which the layer adds after the stage, does not pass through the scanner.

## Follow-ups

1. Listen to and compare with a hardware V1 to C3 recording; the default is the owner's call.
2. B3 Bass stage: whether the instrument applies vibrato to the bass (the ARM sends the type to its object too, with chorus dry 1.0); its enable word was not traced.
3. Port the mute of 10 ticks around a live type change (the stage writes at once).
4. Vox and Farfisa have their own vibrato paths (LFO words, [organ-vibrato-types](organ-vibrato-types.md)); not touched here.

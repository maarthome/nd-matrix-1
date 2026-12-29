# Program fields checked by firmware recall

- **Checked:** 2026-12-28
- **Sources (local, never committed):** OS v1.66 `bank0_CODE.bin` / `bank0_SRAM.bin`, one factory program (`A:12dB Sweep`) with the fields patched, `docs/research/arm-edit-params.csv`.
- **Question:** do the bit positions derived from the firmware field order hold the values the firmware recalls?

## 1. Method

`tools/arm_program_fields.py` writes a distinct value into each field, stores the program as the EEPROM Store record, boots the machine so it recalls it, and reads the value cell of each edit id.

```bash
python tools/arm_program_fields.py target/fw_unpacked/bank0_CODE.bin \
    target/fw_unpacked/bank0_SRAM.bin --eeprom target/oled/eeprom.bin program.ns4p
```

## 2. Result: Per Program output buses

7 of 7 fields recalled as written.

| Field | Id | Bits | Written | Recalled |
|---|---|---|---|---|
| `kAudioRoutingBusOrg` | `0x58` | 294, 2b | 1 | 1 |
| `kAudioRoutingBusLeslie` | `0x59` | 296, 3b | 2 | 2 |
| `kAudioRoutingBusPnoA` | `0x5A` | 299, 2b | 3 | 3 |
| `kAudioRoutingBusPnoB` | `0x5B` | 301, 3b | 1 | 1 |
| `kAudioRoutingBusSynA` | `0x5C` | 304, 2b | 2 | 2 |
| `kAudioRoutingBusSynB` | `0x5D` | 306, 3b | 3 | 3 |
| `kAudioRoutingBusSynC` | `0x5E` | 309, 3b | 1 | 1 |

In the 384 factory programs Organ, Piano A and Synth A store 0 (Main), the Rotary 5 (its default), and Piano B, Synth B and Synth C 4 (follow the left layer, 258 programs) or 0 (126 programs).

## Implications

- `cbin/audio_routing.rs` decodes the buses; the engine applies them to `OutputRouting::bus`, which is heard only in Per Program mode (the default is Global, so the default sound is unchanged).
- The Rotary's stored 4 and 5 are both the engine's Auto (ASSUMED for 4).

## Follow-ups

- Which of the Rotary's stored 4 and 5 is the arrow: needs the menu's value strings.

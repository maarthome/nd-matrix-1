# What the ARM writes to the Leslie when it recalls a rotary program

- **Checked:** 2026-12-23
- **Sources (local, never committed):** OS v1.66 `bank0_CODE.bin` and `bank0_SRAM.bin` in the unicorn harness, the factory backup `Nord Stage 4 Factory Restore RevK v1.66.ns4b`, `tools/arm_dsp_capture.py`, `tools/arm_leslie_recall.py`.
- **Question:** do the words that the opt-in firmware Leslie (`--leslie firmware`) feeds the processor match what the ARM writes for the factory programs with the rotary on?

Tags follow `.agents/rules/provenance-in-code.md`. Words and counts only; no firmware bytes.

## 1. Program set

The 24 factory programs with the Organ section on (scene I or II) and `rotary_enabled` (`ns4 inspect --json`). Speeds: 18 slow, 1 fast, 5 stop. 12 have a drive above 0.

## 2. Results

| Item | ARM at program recall | Native path | Status |
|---|---|---|---|
| Rotor and horn words, slow | `0x22B00`, `0x26000` (18 programs) | same | VERIFIED (run) |
| Rotor and horn words, fast | `0x130500`, `0x14CE00` (1 program) | same | VERIFIED (run) |
| Stop | `0` (4 programs) | same | VERIFIED (run) |
| Horn follower `0xB2FA1`, slow | `0x15D00` | same | VERIFIED (run) |
| Horn follower `0xB2FA1`, fast | `0xBF700` | was `0xBF500`, now `0xBF700` | VERIFIED (run), fixed here |
| Leslie send `0xB2FFA`, dry `0xB2FF6` | `1.0`, `0.0` (24 of 24) | organ fully to the rotary | VERIFIED (run) |
| Drive words `0xB2F2D / 2E / 31 / 32` | not seen by this capture (0 of 24, 12 with drive above 0). **Superseded:** the LLE writes `v / 127` to `2D` / `31` at the boot recall (correction below) | `--leslie-drive boot` (default) leaves them 0; `program` writes `v / 127` | superseded 2026-12-24 |
| Stop program `Leaky Stabs II` | no rotor or horn write at all (only the boot word `0xC000` at `0xB2FA1`) | writes 0 | open |

## 3. The follower word

| Step | Law | Status |
|---|---|---|
| Speed word (`0xC020D68C`) | `int(f32(hz) * 8388607 / 11025) << 8` for the ARM's nominal Hz | VERIFIED (code, run) |
| Follower | `int(2 * (horn_word * c)) << 8`, `horn_word` the horn's integer word, `c = 0.2876212` the double at rotor state block `+0x58` (stored by the constructor, `0xC0118428`) | VERIFIED (code, words at 0.80, 0.86 and 7.0 Hz) |

The earlier factor `0.5748 x` the horn's Hz (EMPIRICAL) matched the slow words only. At the three fast choices (6.5, 7.0, 7.5 Hz) it is 2 or 3 units low in about 3,000. Only 7.0 Hz was observed on the ARM; 6.5 and 7.5 Hz follow from the law.

## Reproduce

```bash
C=target/fw_unpacked
uv run --with unicorn --with capstone python tools/arm_screens.py boot $C/bank0_CODE.bin $C/bank0_SRAM.bin --out target/oled/state.bin
uv run --with unicorn --with capstone python tools/arm_store.py store $C/bank0_CODE.bin $C/bank0_SRAM.bin --state target/oled/state.bin --out target/oled/eeprom.bin
uv run --with unicorn --with capstone python tools/arm_dsp_capture.py batch $C/bank0_CODE.bin $C/bank0_SRAM.bin --eeprom target/oled/eeprom.bin --out target/rotary24_dsp --workers 2 <directory with the 24 .ns4p files>
python tools/arm_leslie_recall.py target/rotary24_dsp
```

The programs come out of the backup with `ns4 backup <file> --extract <entry> <out>`.

**Correction (2026-12-24, [leslie-cab-tables](leslie-cab-tables.md)):** the LLE's ARM does write `v / 127` to `0xB2F2D` / `0xB2F31` at the boot recall of a stored program; the capture above did not show it.

## Implications

- The speed words and the sends of the native firmware Leslie match the ARM for the factory rotary programs.
- The recall and an edit ([organ-preamp-search](organ-preamp-search.md) s10.1) both write the drive words. `--leslie-drive boot` stays the default only because the organ level entering the processor differs from the firmware, so `program` saturates too hard ([leslie-cab-tables](leslie-cab-tables.md) section 3).
- No default changes: the follower sits inside the opt-in `--leslie firmware` path.

## Follow-ups

- Whether a program change after boot writes the drive words as the boot recall does, and whether the hardware does (needs the instrument).
- Why `Leaky Stabs II` sends no rotor or horn word.

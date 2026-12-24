# The half pedal damping of the piano from the ARM

- **Checked date:** 2026-12-24.
- **Sources (local, never committed):** OS v1.66 ARM image under the unicorn harness, factory bank v1.66. Nothing was checked on hardware.
- **Question:** the follow-ups of [piano-soft-release-pedal](piano-soft-release-pedal.md): what damping does a half pedal (CC64 = 64) give per sound, and what is the key-up level afterwards?

## Result

| Item | Result | Tag |
|---|---|---|
| Source of the word | `F16 = -T[code] / 2^23`, `T` the 101-entry table at `CODE + 0x52B8C8`; it is the exponential release law ([piano-release-time](piano-release-time.md)) | VERIFIED (listing `0xC00B7244..0xC00B7298`, runs) |
| Code | per-key release code (file byte `0x238 + note`) plus an offset, at most 100 | VERIFIED (runs with the three code fields patched apart) |
| Two-voice classes (1, 2, 3, 5, 6) | main voice (record 81) offset 15, added voice (record 80) offset 28 | VERIFIED (Velvet Grand, EP1: 6 of 6 notes; the voices told apart by their level words) |
| Single-voice classes | offset 0 (the ordinary time of the key code) | VERIFIED (Ballad EP1, class 15: 3 of 3); EMPIRICAL on 7, 14, 16 (one note each) |
| Clavinet (class 4) | the note is held (`F16 = 1.0`) | VERIFIED (3 of 3) |
| Pedal pressed half after the note-on | the same words | VERIFIED (Velvet Grand, Clavinet D6, note 60) |
| Key-up sample level after a half pedal | equal to a plain release with Soft Release off. With it on it differs (Velvet note 60 velocity 90: `0.5176` against `0.4559`; note 36: `0.4506` against `0.4061`; velocity 30: equal) | VERIFIED (run); the law of the difference is not traced, not ported |

## Port

`--firmware-piano-half-pedal` (`PianoLayer::firmware_half_pedal`, default off): a voice released under a half pedal takes `44 ms * 2^((key_code + offset - 46) / 6)` while the pedal stays half down, or holds on the Clavinet; after the lift it takes the ordinary release. The time comes from the release law, within 2.2 % of the table, so nothing is read from the image. Without the switch the engine keeps its fixed 180 ms (ASSUMED). The added voice of Unison takes the added voice's offset (ASSUMED: not run).

## Reproduce

```bash
uv run --with unicorn --with capstone python tools/arm_piano_half_pedal.py \
    target/fw_unpacked/bank0_CODE.bin target/fw_unpacked/bank0_SRAM.bin --cache target/keydown.snap \
    --ns4b "<backup>.ns4b" --npno "Piano/Grand/Velvet Grand Med 6.1.npno"
```

## Implications

- A half pedal rings much longer than the engine's 180 ms: on a grand at code 46, 247 ms for the main voice and 1.1 s for the added one.

## Follow-ups

- The key-up level law after a half pedal with Soft Release on.
- The half pedal band of the pedal jack (MIDI has the one value 64).

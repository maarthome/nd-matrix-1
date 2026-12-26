# B3 voices: partial order, contact delays, percussion trigger

**Checked:** 2026-12-24
**Sources (local, never committed):** the OS v1.66 update file, `target/fw_unpacked/bank0_{CODE,SRAM}.bin`, the booted ARM harness, ARM listings read in a scratch directory, the v1.68 update file (table positions and the golden test only).
**Question:** OQ18 and [b3-stage-fw](b3-stage-fw.md) leave the "per press voice slot jitter" of the B3 stage undecoded. What decides which voice each partial takes and when it starts, and can the stage do the same?

## Answer

Nothing is random. The B3 (model 0) uses the Bass object's routines ([organ-bass-allocator](organ-bass-allocator.md)): the voice pool, the envelope tables and the contact delay table. The order of the drawbar partials of a key-down comes from a firmware table, indexed by the call counter. The port (`organ/b3_key_alloc.rs`, Python `tools/organ_b3_alloc.py`) writes what the ARM writes. It is opt-in (`--b3-voice-alloc on` with `--b3-processor on`).

## 1. Routines

| Address (v1.66) | Role |
|---|---|
| `0xC00BF890` | key-down of one item (drawbars, then percussion) |
| `0xC00BF610` | key-up of one item |
| `0xC00BEA08` | one partial: voice choice and voice words |
| `0xC00BAAE4` | gain word of an item (soft clip of its sum) |
| `0xC00AFC18` | percussion trigger voice |

## 2. Data

| Data | Where | Note |
|---|---|---|
| partial order of the drawbar item | `0xC02B0EE8`, 17 rows of 9 words, row = `calls % 17` | every row is a permutation; `calls` counts item key-downs (percussion included) |
| contact delay | `0xC027B940`, row `calls % 17`, column = index among sounding partials | the Bass table |
| release delay | `0xC02B048C`, column = index among sounding partials; key-up keeps entry order | a second row is used when the routine's third argument exceeds `0x384`; MIDI release velocity 127 gives 656, so it is not ported |
| drawbar wheels | window position + 24 (`b3-fw-keys.csv`) | equal to the booted ARM item for keys 24..=108 |
| drawbar taper | the key taper table (`b3_key_taper.rs`) | equal for keys 24..=108 |
| drawbar level | `[0,3,6,13,22,39,62,87,127]` per position | |
| percussion wheels | `fold(key)` and `fold(key + 7)`, folded by octaves into 24..=102 | equal for all 128 keys |
| percussion taper | the percussion weight table (`b3_perc_weights.rs`) | equal for all 128 keys |
| percussion levels | `[127, 0]` (2nd) or `[0, 127]` (3rd); unchanged by soft and fast | |
| percussion gain | `0xC02AFF88`: 15 shifts and 15 bases, segments of `2^21`, `0x75FE00` above | the drawbar item uses the Bass table |

The ARM numbers generator wheels as MIDI note - 12.

## 3. Percussion item

| Behaviour | Value |
|---|---|
| partial order | entry order (not the table) |
| contact delay | the table's delay + 100 ticks of 24 kHz |
| first key while no percussion key is held | one extra voice: next attack entry, no delay, ring word `0xB32E7`, level `2^16`, bus `0xB45B6`, then gate `DM 0xB44C2 = 0` |
| after the last key-up | gate `0x34000000` |
| output bus, window, gain word | `0xB45B2`, `0x95241`, `0xB44CB` |

## 4. Verification

`tools/arm_b3_alloc_oracle.py` compares every PNO write and the 20 voice records on random MIDI keys (36..96, random velocities), percussion off, 2nd and 3rd harmonic, drawbars `888888888` and `803006040`, then changes a drawbar under the held keys and compares the window and gain words. The model takes wheels, tapers and levels from the OS file, not from the ARM's memory.

```bash
uv run --with unicorn --with capstone python tools/arm_b3_alloc_oracle.py \
    target/fw_unpacked/bank0_CODE.bin target/fw_unpacked/bank0_SRAM.bin KEYDOWN.snap \
    --drawbars 888888888 803006040 --percussion off second third --seeds 1 --length 50
```

Run of 2026-12-24 (v1.66): 50 events per case, then a drawbar change under 4 held keys. Writes, voice records and the words after the change are equal in all six cases.

| Drawbars | Percussion | Writes | Words after the change |
|---|---|---|---|
| 888888888 | off / 2nd / 3rd | 5189 / 5966 / 5966 | 17 / 22 / 22 |
| 803006040 | off / 2nd / 3rd | 2619 / 3351 / 3351 | 17 / 22 / 22 |

| Check | Status |
|---|---|
| key-down and key-up writes and voice records | VERIFIED (run) |
| windows and gains after a drawbar change under held keys | VERIFIED (run) |
| Rust port against the ARM's fixed script, v1.66; same result with the v1.68 file | VERIFIED (`b3_key_alloc_tests.rs`, needs the file) |
| percussion harmonic change or switch-off under held keys | ASSUMED |
| reset of the voices when the stage stops | ASSUMED (ours) |
| output of the stage against the oracle routines, sample for sample | VERIFIED (section 5, 2026-12-26) |

## 5. Audio against the oracle (2026-12-26)

`organ/b3_bass_fw/stage_audio_oracle.rs` runs the stage (`--b3-voice-alloc on`, exact mode) beside the `nord-sharc` interpreter, which executes the generator `0x121BBE` and processor `0x121E2B` out of the PNO core 1 image of the OS update file with the entry points and presets of `sharc-chain`. The oracle starts from the stage's DM window and then gets every word the key events write, before the same call. Nothing the routines compute is copied across.

| Item | Value |
|---|---|
| Script, 1,564 calls (3,128 samples at 43,402 Hz) | held chord, a key added, a drawbar move, release, one key repeated six times, more keys than voices over 36..96 and their release |
| Cases | percussion off; 2nd harmonic; 3rd harmonic, fast and soft |
| Differing output samples | **0** in each case, OS v1.66 and v1.68 files |
| DM window after the script | equal, every word |
| Event words forwarded | 1,714 / 1,991 / 1,996 |
| Can it fail | without forwarding, 3,088 differing samples (2nd and 3rd harmonic cases); one bit flipped in one word, 920 to 976 |

```bash
NS4_WAVE_TABLES=<OS update file> cargo test --release -p nord-core --lib stage_audio_oracle -- --nocapture
```

VERIFIED (run). Without the file the tests skip, so CI does not run the comparison. Not covered: the fast mode (`--b3-processor-fast on`, not bit identical by design), the conversion to the host rate (ours), the other slots and modules of the full pass, and the equality of these writes with the ARM's (section 4, a separate check).

## Implications

- The captured voice records (`b3-voice-slots.csv`) and the replayed window words are not needed when the switch is on.
- The writes (section 4) and the audio from them (section 5) are both checked. A flip still needs a listening decision.

## Follow-ups

1. Periodic tonewheel leakage on the B3 windows (`0xC00BD9E0`): ported for the Bass only.
2. (Done 2026-12-26, section 5.) The complete `sharc-pass` chain (all slots and modules) with these words is still not run.
3. Poly percussion: the ARM path read here is single trigger.

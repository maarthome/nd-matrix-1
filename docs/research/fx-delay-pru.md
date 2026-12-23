# The piano and synth delay time is run by PRU0

- **Checked:** 2026-12-23
- **Sources (local, never committed):** OS v1.66 (`bank0_CODE.bin`, `bank0_SRAM.bin`), the PRU0 program the boot loads (`tools/pru_delay.py extract`, 1228 bytes, kept under `target/`), the `unicorn` harness with the stage install rig (`tools/fx_enable.py`), the interpreter `tools/pru_emu.py`. Numbers only. Follows [fx-delay-fade](fx-delay-fade.md) s2.
- **Question:** where does the ARM delay time method `0xC01FF70C` send the time of the piano and synth units, and what happens on a change?

## 1. Path

The AM1808 PRU0 (data RAM `0x01C30000`, instruction RAM `0x01C38000`) moves the delay memory of the piano and synth units. The ARM writes a 12 byte record per unit:

| Offset | Field | Meaning |
|---|---|---|
| `8 + 12 u` | `lenA` (u32) | delay in samples of the unit (synth `2F`, piano `F`) |
| `+4` | `lenB` (u32) | the previous delay |
| `+8` | `step` (u16) | weight step (Digital) or pole numerator (Analog) |
| `+10` | `flags` (u8) | bit 7: two samples a frame (synth); bit 6: glide |

Record 0 to 2 are the synth units, 3 and 4 the piano units. VERIFIED (ARM writes in the harness for units 0 and 4; the unit table in the program).

Once a DSP frame the program reads the two taps from SDRAM, updates the weight and hands taps and weight to the DSP, whose routine computes `w A + (1 - w) B` (`fx/fw_delay.rs`, `tap`).

## 2. What the ARM writes

`0xC01FF70C` called on the delay object with three successive times (harness):

| Mode (`object +0x78`) | Writes per change |
|---|---|
| Digital (0) | `lenB = old`, `step = 0` (weight to 0), `lenA = new`, `step = 15` |
| Analog (1) | flags bit 6, `step = 8190` once (setter `0xC020564C`); then only `lenA = new` |

VERIFIED (run, units 0 and 4). The organ unit gets DSP words instead ([fx-delay-fade](fx-delay-fade.md)).

## 3. The program, executed

`python tools/pru_delay.py check target/pru0.bin`, synth and piano records:

| Item | Result | Tag |
|---|---|---|
| Fade weight after `n` frames | `min(15 n, 32768)` at `n` = 1, 10, 1000, 2184, 2185, 3000; full on frame 2185 = 50.3 ms | VERIFIED |
| Glide, position error after 4096 frames | 0.36766 of the start (pole `8190/8192`: 0.36783); time constant **94.3 ms** | VERIFIED |
| Taps | `lenA` and `lenB` samples behind the write position (two samples a slot on synth) | VERIFIED |

So all three delay units cross-fade for 50 ms in Digital mode. In Analog mode piano and synth glide with 94 ms, not the organ's 75 ms that the port had `ASSUMED` for them.

## 4. Port

- `FirmwareFx::delay_time_fade` now runs on every unit.
- `FirmwareFx::delay_analog_fw` uses the 8190/8192 pole on piano and synth.
- Both stay off by default. The default render is unchanged.
- A Master Clock tap is a live change: it no longer drops the fade or snaps the Analog glide (`retune_delay_time`; only a program load snaps).

## 5. Limits

- ASSUMED: a change during a fade waits for its end. The firmware restarts from the previous target on every call, and the period of its rate limit is not measured.
- The interpreter covers only the instructions this program uses; no second PRU reference checks it. The measured weight and pole agree with the words the ARM writes.
- No hardware recording.

## 6. Factory programs

161 of 384 programs have a piano or synth delay on; 50 of them have one in Analog mode. None morphs the time of a Digital one. A static render changes only through the Analog glide at program start (`delay_analog_fw`); the fade is heard when the time is turned or automated.

## Implications

- The roadmap item "delay time change on the piano and synth units" is closed.

## Follow-ups

1. Measure the ARM's rate limit on time writes.

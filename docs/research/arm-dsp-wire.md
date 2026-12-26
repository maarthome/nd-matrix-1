# Research: ARM to DSP message wire, flow control and delivery time

- **Checked:** 2026-12-26
- **Sources (local, never committed):** OS v1.66 `bank0_CODE.bin` and `bank0_SRAM.bin`, the DSP images (`core{1}_sram.bin`, `core1_l2.bin` of FX, PNO, ORG), the start-up EEPROM with one stored program; `tools/arm_dsp_wire.py`, `tools/arm_xref.py dis`, `crates/nord-lle/tests/lle_link_checks.rs`, `lle_engine_run --dump-msgs`; [arm-param-messages](arm-param-messages.md), [dsp-rx-protocol](dsp-rx-protocol.md), [periph-header-check](periph-header-check.md). Bean `ns4-lla6`, audit row A06.
- **Question:** When does a message the ARM sends reach DSP data memory, and can it be later than the next pass?

```bash
uv run --with unicorn --with capstone python tools/arm_dsp_wire.py regs target/fw_unpacked/bank0_CODE.bin target/fw_unpacked/bank0_SRAM.bin
NS4_LLE_DIR=<image dir> cargo test --release -p nord-lle --test lle_link_checks -- --nocapture
lle_engine_run --dir <image dir> --ticks 8000 --runs 1 --dump-msgs DUMP            # add --tick-budget hardware
python tools/arm_dsp_wire.py flow DUMP
```

## 1. The wire

| Direction | ARM side | DSP side | Status |
|---|---|---|---|
| Parameter writes to FX, PNO, ORG (path 2) | 32-bit stores to EMIFA CS3 (`0x62004014/18/1C`), three per message: system address, 0, value | link port LP1 receive DMA of the chip's Core1 (`0x30FFF080`, channel config `0x14223`) | ARM side VERIFIED (disassembly and boot run), DSP side VERIFIED (core model, section 2) |
| Parameter writes to SY, SMP (path 1) | EMIFA CS3 `0x6200000C` / `0x62000010`, two words | not traced | ARM side VERIFIED |
| Reads | SPI1 master (`0xC0066E64`) | SPI2 slave of the DSP ([dsp-rx-protocol](dsp-rx-protocol.md) section 2) | format VERIFIED, DSP side ASSUMED (names) |

The runtime parameter writes do **not** use the ARM's SPI controller. What turns a CS3 store into link port traffic is board logic (no ARM code does it), so the link port clock is not in the OS update. The boot writes one EMIFA control register (`0x68000048`, `0x1`) and no `CE3CFG`, so the CS3 write timing is set by the boot loader or left at reset (VERIFIED for the update up to the main loop).

**SPI1 format of the DSP device (VERIFIED, `regs`):** `SPIFMT2 = 0x00160710`: 16-bit characters, prescale 7, polarity 1, phase 0, bit 20 set (LSB first; bit names other than prescale and length ASSUMED). The format routine divides the constant 228,000,000 by the requested 28,500,000 (`0xC024BB54`), so the clock is **28.5 MHz** if the module clock is 228 MHz (ASSUMED for the board, OQ47). Three 32-bit words shift in **3.37 us**, 7.3 % of a 46.08 us pass, without chip-select and delay gaps.

## 2. DSP side: no receive routine (VERIFIED on the core model)

`lle_link_checks` boots Core1 of FX, PNO and ORG with the 2157x peripheral models, then puts one frame on LP1:

| Check | Result (all three) |
|---|---|
| LP1 receive DMA configuration | `0x14223`: enabled, interrupt field (bits 21:20) 0 |
| SHARC instructions from the third word to the data memory store | 0 |
| SEC source 79 (LP1 done) | not raised |

The receive ring is the one of [dsp-rx-protocol](dsp-rx-protocol.md) section 2 at `0x20004190`: word 1 becomes the target address, word 2 is dropped, word 3 is stored there. That note listed the channel's peripheral as unknown; it is LP1 (`periph-header-check`). There is no receive interrupt service routine, so **its length is 0 cycles**, and the window from the last link word to the store is the DMA's own transfer time. The model does that at once; the hardware figure is not known (no timing source). Core2 words are stored by the same Core1 channel through the `0x28800000` L1 window.

## 3. Flow control (`0xC006CA48`, VERIFIED, disassembly)

Per comm object, in messages: `since` (`+0x10`), `in_flight` (`+8`), `held` (`+4`), block size (`+0x24`: SY `0x40`, SMP `0x10`).

1. If `since + n > 0x40` and the DSP has toggled its GPIO line: acknowledge (`in_flight -= min(held, block)`, `since = 0`, `held = in_flight`, toggle the output line).
2. While `in_flight + n > 0x100`: wait for the toggle and acknowledge. After `0x12C0` timer ticks without one it reports `DSP %d Comm Error`.
3. The sender then adds `n` to `since` and `in_flight`.

Who calls it:

- `n = 1`: every path 1 message. Boot run: 314 calls, 314 path 1 messages (290 SY, 24 SMP).
- `n = 2`: SPI read requests to SY and SMP (30,021 calls in the harness boot, mostly one poll loop that the harness answers with zeros).
- Path 2 senders and writers (`0xC0062D28`, `0xC0062D60`) do **not** call it: about 80,000 path 2 messages in the same boot made no call. The ARM does not gate FX, PNO or ORG writes in software.

**Start-up program load** (`lle_engine_run`, 1,516 SMP messages, no SY message; reads not counted):

| Tick budget | Largest burst in one ARM tick | Calls finding the window full, DSP never toggles inside a tick | Calls finding it full, DSP always already toggled |
|---|---|---|---|
| legacy (200,000) | 372 | 464 | 76 |
| hardware (19,000) | 372 | 222 | 76 |

So on hardware some SMP sends can wait, and how long depends on how fast the SMP drains its FIFO, which this does not measure. The harness returns 1 from the routine at once, so the ARM never waits there. The ring is assumed empty at the start of each tick in the "never toggles" column.

## 4. What this decides (D1673)

The engine keeps "before the target node's next pass". Known: the DSP adds no instruction and no interrupt; path 2 has no software gate. Not known: the board logic's latency and the link port clock. The only measured wire time on this board (the 28.5 MHz SPI read port) is 7.3 % of a pass for three words, which is a scale, not a bound on the link port.

## Implications

- A latency model would need a number that neither the OS update nor the DSP images hold.
- A message that arrives near a pass boundary can land one pass earlier or later than in the engine. The engine's own tick grouping moves more than that ([arm-tick-budget](arm-tick-budget.md) s4).
- SY and SMP writes can be held back by flow control during a program load; the engine does not model it.

## Follow-ups

- Logic analyzer on one key-down group (CS3 strobes or link port clock against the DAC word clock): needs the unit (OQ).
- Measure how fast the SMP and SY drain their FIFOs on the core model, then give the flow counts a time.

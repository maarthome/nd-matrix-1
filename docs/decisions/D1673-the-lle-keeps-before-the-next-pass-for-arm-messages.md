### D1673. The LLE keeps "before the next pass" for ARM messages

- **Status:** proposed
- **Decided by:** (owner)
- **Context:** The engine applies an ARM message before the target node's next pass, with no wire or DMA time. FX, PNO and ORG writes go over EMIFA CS3 and are stored by the chip's Core1 through link port DMA, with no interrupt and no SHARC instruction. Board logic and link port clock are not in the OS update. SY and SMP writes pass a 256-message flow-control window that a program load can fill ([arm-dsp-wire](../research/arm-dsp-wire.md)).
- **Decision:** No latency model and no flow-control model. The delivery time stays `ASSUMED`.
- **Why:** The DSP side adds nothing to model, and the remaining wire time has no source. A made-up number would move messages between passes without evidence.
- **Alternatives:** Delay by the 3.37 us of the SPI read port (rejected: another wire). Model SMP flow control (rejected for now: needs the SMP FIFO drain rate).
- **Impact:** `lle-engine.md`, `msg.rs` comments, audit row A06, OQ102. No behaviour change.

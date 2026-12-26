### D1474. A pass hook declares what `before` reaches and what `after` writes

- **Status:** proposed 2026-12-24
- **Decided by:** pending the user (task from the parent session: parallel passes with firmware routing)
- **Context:** D1469 gave `PassHook` one mask, `touches`. The firmware routing hook feeds the SY frame to three synth cores in `before`, so with one mask those cores tie each other although they only read it, and every pass stayed serial.
- **Decision:** `before_touches(node)` and `after_writes(node)`. A node waits for the wave only when its `before` reaches a node of the wave or one the wave's `after` calls read or write, or one of those calls reaches it (`after_writes` covers reads too). The routing hook declares both.
- **Why:** Only two orders change in a wave (a `before` moves ahead of earlier passes and `after` hooks, a pass ahead of earlier `after` hooks), so these two masks are what the rule needs.
- **Alternatives:** Keep one mask (firmware routing stays serial). Declare reads and writes per call (more to keep right, no extra wave today).
- **Impact:** `PassHook` API; `fw_route/footprint.rs`. Specs: [lle-engine](../specs/lle-engine.md). Numbers: [threaded-bus](../research/threaded-bus.md) s6.1.

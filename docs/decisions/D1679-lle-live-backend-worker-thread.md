### D1679. The live LLE backend renders on a worker thread and stays silent when it falls behind

- **Status:** accepted
- **Decided by:** Claude (package W13 session)
- **Context:** The engine is 28x to 65x slower than real time and the real ARM0 allocates while it runs ([lle-live-backend](../research/lle-live-backend.md)). The plugin needs an opt-in backend that can not harm the host.
- **Decision:** A worker thread owns `LleEngine`; the audio callback only reads a frame ring. An empty ring gives counted silence, never the normal engine's sound; a failed engine hands the output back to the normal engine. The backend is behind the cargo feature `lle`, off by default, and needs `NS4_LLE_DIR`.
- **Why:** The callback must not allocate, block or wait. Mixing in the normal engine during a shortfall would switch engines without saying so.
- **Alternatives:** Step the engine in the callback (misses every deadline). Fall back to the normal engine on underrun (two engines alternating). Build the backend into every plugin (ships an emulator nobody can use in real time).
- **Impact:** `crates/nord-plugin` (`lle_bridge/live.rs`, `live_engine.rs`, `lib.rs`, feature `lle`), [lle-io](../specs/lle-io.md), bean `ns4-lle6`. The default engine and its audio are unchanged. D2 and D246 are unchanged.

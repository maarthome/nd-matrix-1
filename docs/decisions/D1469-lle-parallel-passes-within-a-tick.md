### D1469. The LLE engine runs the passes of a tick in parallel, opt-in

- **Status:** proposed 2026-12-24
- **Decided by:** pending the user (task from the parent session: faster offline oracle)
- **Context:** `AudioBus::run_tick` runs every SHARC pass in turn. A pass sees only frames of earlier ticks, but `PassHook`s (SY pitch link, firmware routing, core aliases) move memory between chips inside a tick. `ThreadedBus` has no hooks.
- **Decision:** `AudioBus::set_threads` (default 1) runs the passes on a worker pool in waves. `PassHook::touches` names the nodes a hook reaches; the default is all nodes. Only the SY pitch link declares less.
- **Why:** Same digest and host buffer at every thread count, and the order a hook depends on is kept by construction.
- **Alternatives:** Add hooks to `ThreadedBus` (hooks borrow all nodes, which the threads own). Make it the default (the identity evidence is a few programs; the pool waits on a mutex and is not a real-time path).
- **Impact:** `BusNode` is `Send`. New `lle_engine_run --dsp-threads`. Specs: [lle-engine](../specs/lle-engine.md). Numbers: [threaded-bus](../research/threaded-bus.md) s6.
- **Update 2026-12-24 (owner):** #1474 (firmware routing footprint, [D1474](D1474-lle-pass-hook-footprints-before-and-after.md)) is merged, and threads stay an option (`--dsp-threads`, default 1), to be validated later. The speedup with `--fx-routing firmware` is **not** validated: 1.2x to 1.4x on the interpreter in the author's sessions, none in a second session (12.9 to 13.4 s; `uop` unchanged). Causes and reproduction: [threaded-bus](../research/threaded-bus.md) s6.2; bean `ns4-tqci`.

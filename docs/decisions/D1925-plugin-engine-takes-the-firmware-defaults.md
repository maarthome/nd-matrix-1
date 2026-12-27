### D1925. The plugin engine takes the firmware defaults

- **Status:** proposed 2026-12-27 (merging the pull request accepts it)
- **Decided by:** task for the repository owner; the owner decides by merging.
- **Context:** the owner reported that the plugin sounds much quieter than the recordings. The plugin engine was a raw `Stage4Engine`; the standalone and the CLI apply `FirmwareOptions::default()` ([plugin-level-compare](../research/plugin-level-compare.md)).
- **Decision:** `new_plugin_engine` applies `FirmwareOptions::default()`.
- **Why:** D73 and later decisions made these defaults for every user of the engine options. The plugin missed them, and lost a layer on some programs.
- **Alternatives:** turn on firmware routing only (rejected: up to 1.8 dB of difference stayed on 7 of 32 programs from the three synth switches); change the raw engine default (rejected: D22 keeps it for tests and tools).
- **Impact:** a DAW project can sound different after the update: firmware layer routing, ladder envelope law, ladder rate, oscillator before the filter. The plugin golden hash is re-recorded on Linux. No engine, CLI or standalone change.

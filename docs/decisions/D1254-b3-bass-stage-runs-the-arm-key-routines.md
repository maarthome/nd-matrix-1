### D1254. The opt-in B3 Bass stage runs a port of the ARM's Bass key routines

- **Status:** accepted 2026-12-23
- **Decided by:** agent, on the task from the repo owner to decode the allocator and drive the stage from the captured tables
- **Context:** The stage drove the nine drawbar items of organ record 0, which a real B3 Bass note-on does not call, and wrote nothing on key-up ([organ-bass-real-path](../research/organ-bass-real-path.md)).
- **Decision:** The Bass variant of the stage writes what `0xC00BF890`, `0xC00BF610` and `0xC00BEA08` write ([organ-bass-allocator](../research/organ-bass-allocator.md)). Its tables are read at setup from the user's OS file and found by content hash; partials and drawbar levels are the tracked captures. Only the 16' and 8' drawbars reach it. The periodic leakage routine is not ported. The stage stays opt-in.
- **Why:** It matches the ARM write for write; the old path was a different instrument state.
- **Alternatives:** keeping the record 0 path (rejected: not what the instrument does); feeding the new window words to the old voice records (rejected: neither path); porting the leakage routine now (deferred: about -57 dB).
- **Impact:** `organ/b3_bass_alloc.rs`, `b3_bass_tables.rs`, `b3_bass_partials.rs`, `b3_bass_layer.rs`, `b3_bass_stage.rs`, two tools. With the option on, the Bass is 0.2 to 1.5 dB RMS quieter at drawbars 8/8 and ignores drawbars 3 to 9 and the percussion harmonic. Default audio unchanged. Replaces the Bass key tables of [D466](D466-the-b3-bass-stage-follows-drawbars-and-percussion-harmonic-g.md); the B3 model variant keeps its own.

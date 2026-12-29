### D2004. Poly key pressure is channel aftertouch

- **Status:** proposed
- **Decided by:** agent session for `ns4-mcfu`; the owner reviews it with the pull request.
- **Context:** the engine dropped `0xA0`. The booted ARM queues it with channel pressure and its consumer reads the channel and the value only ([midi-cc-open-controllers](../research/midi-cc-open-controllers.md)).
- **Decision:** the engine acts on poly pressure of any key as channel aftertouch of the same value, by default. `--legacy-midi-cc` and `--legacy-all` ignore it. MIDI learn does not take it as a source. The same pull request receives CC 93, 94, 95, 107 and 110 under the existing opt-in of [D1877](D1877-appendix-controllers-on-layer-a.md).
- **Why:** the behaviour is read from the running firmware, and nothing changes until a controller sends poly pressure. It follows the default of [D1836](D1836-midi-controllers-the-manual-omits.md).
- **Alternatives:** opt-in (a player with a poly aftertouch keyboard would get no aftertouch and not find the switch); the highest pressure of all keys (the firmware keeps no per key state).
- **Impact:** a MIDI part with poly pressure now moves aftertouch morphs.

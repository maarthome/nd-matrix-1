### D1877. Appendix II controllers are received and act on layer A

- **Status:** accepted
- **Decided by:** agent session for `ns4-mnga`; the owner reviews it with the PR.
- **Context:** the engine ignored most numbers of manual Appendix II (p.68-70). The booted ARM writes a parameter for each of them ([midi-cc-firmware](../research/midi-cc-firmware.md)).
- **Decision:** the engine receives 25 of them by default. `--legacy-appendix-cc` (and `--legacy-all`) ignores them. The value law is `min + (v * (max - min + 1)) >> 7` (`ASSUMED` for these numbers), and the value acts on layer A of its section, as the NRPNs do.
- **Why:** the numbers and ranges are read from the firmware, the manual lists them, and nothing changes until such a controller arrives.
- **Alternatives:** opt-in (a controller mapped from the manual would seem dead); every layer of the section, as CC59 / CC60 do (moves layers the player did not address); wait for a layer focus state (keeps them ignored).
- **Impact:** a MIDI part that already sends these numbers now changes the sound. Without them nothing changes. CC59 / CC60 and the NRPNs keep their targets.

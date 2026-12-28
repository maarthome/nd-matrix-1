### D1985. The synth units' amp cabinet is the default when an update file is loaded

- **Status:** proposed 2026-12-28 (decided when pull request 1985 is merged)
- **Decided by:** the owner asked, through the orchestrating session, to close the open audio gaps, with default changes only where matched to the firmware; the merge decides.
- **Replaces:** the default of [D1248](D1248-synth-units-amp-cabinet-is-ported-opt-in.md) (the port itself stands).
- **Context:** synth layers with a Twin, JC or Small amp played the organ unit's cabinet. The synth units install their own routine and words, about 6 dB louder ([fx-synth-cabinet](../research/fx-synth-cabinet.md)). D1248 kept the port opt-in until guard numbers existed (D22).
- **Decision:** `FirmwareFx::synth_cab` is on by default and in `ALL`. `--legacy-synth-cab` (also `--legacy-fx-ports`, `--legacy-all`) turns it off. Without `NS4_WAVE_TABLES` nothing changes and nothing is printed. `--fx-synth-cab` without a readable file stays an error.
- **Why:** the words match the ARM image word for word, the routine matches the oracle, and the installed chain passes the cabinet's level (s2, s6). Against the full LLE, 6 of the 7 changed programs score better and 1 worse ([census-families-2026-12-26](../research/census-families-2026-12-26.md) s6). The 24 guard programs render bit for bit the same (s8).
- **Alternatives:** keep it opt-in (rejected: the old cabinet is the organ unit's, ASSUMED for synth layers); normalise the level to the organ cabinet (rejected: no evidence, D1248).
- **Impact:** with an update file, 7 of 384 factory programs change, 6 by more than 0.5 dB and at most +5.9 dB RMS. No new clip, silence, NaN or panic. The step from `2F` to `F` stays ASSUMED. No hardware recording. The plugin does not set `NS4_WAVE_TABLES` from its saved settings, so there the switch has nothing to run unless the variable is set.

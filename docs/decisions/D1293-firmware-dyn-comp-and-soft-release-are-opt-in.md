### D1293. The firmware Dyn Comp law and Soft Release data are opt-in

- **Status:** accepted
- **Decided by:** agent (opt-in only, D22)
- **Context:** the ARM applies Dyn Comp in its level law for version 6 libraries except harpsichords, and takes Soft Release from per-sound data: a second key-up level table and, on exponential sounds, a second release code ([piano-dyncomp-soft-release](../research/piano-dyncomp-soft-release.md)). The earlier "no ARM word carries Dyn Comp" result, the premise of D450, was a harness error.
- **Decision:** add `--firmware-piano-dyn-comp-law` and `--firmware-piano-soft-release`, two separate switches in no bundle. D450's switch stays as it is.
- **Why:** both are read from the ARM but neither has a hardware check, and the Soft Release time is applied as a ratio on the engine's own release constant.
- **Alternatives:** make them the default (needs guard numbers and the owner's approval); fold them into `--piano-type-gating` (that switch follows the manual by type, these follow the sound's data); remove D450's switch (it still describes the LLE).
- **Impact:** default renders are unchanged. With the Dyn Comp switch on, the engine's power law and output compressor do not run for sounds with a level model.

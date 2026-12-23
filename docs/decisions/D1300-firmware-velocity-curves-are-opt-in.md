### D1300. The firmware Aux KB and Extern velocity curves are opt-in

- **Status:** accepted
- **Decided by:** agent (opt-in only, D22)
- **Context:** the ARM applies Aux KB "Keyboard Curve" to received notes and Extern "Keyboard Velocity" to transmitted ones through tables in its image ([system-velocity-curves](../research/system-velocity-curves.md)). The engine used assumed powers.
- **Decision:** add `--firmware-velocity-curves`, in no bundle. The tables are read at setup from the user's OS update file (`NS4_WAVE_TABLES`); without one the engine keeps its own curves. Aux notes reach piano and synth as the velocity whose internal value is nearest.
- **Why:** run on the ARM for all 127 velocities, but no hardware check, and the default Medium would change the loudness of every Aux setup. No closed form fits, and the tables must not be committed (D128).
- **Alternatives:** polynomial fits committed as constants (3 to 8 steps off, a compressed copy of the tables); carry the internal velocity into piano and synth (exact, much larger change); make it the default (needs the owner's approval).
- **Impact:** default behaviour and renders are unchanged. With the switch on, Aux Medium (the default setting) plays quieter and Extern Medium is no longer the identity.

### D1438. The Ladder24 resonance gain is read from the OS update file under `--synth-filter-drive`

- **Status:** proposed 2026-12-24 (decided when the PR is merged)
- **Decided by:** task from the coordinating session of the repository owner's synth work; the merge decides.
- **Context:** the Ladder24 stage reads an output gain from a 129 word table that follows the resonance, and the drive stage applies it. The native ladder lacked it and was 2 to 6 dB quieter than the emulation.
- **Decision:** with the switch, a Ladder24 layer with the filter on multiplies the drive output by the table read at run time from `NS4_WAVE_TABLES`. Without the file the gain is 1. No new switch.
- **Why:** the chip applies it inside the drive stage, which the switch ports. A curve fitted closely enough to use regenerates the table, which D128 does not allow in the repository.
- **Alternatives:** a fitted closed form (rejected: it regenerates the table). A separate switch (the two are one stage on the chip).
- **Impact:** default renders unchanged. With the switch and the file, resonant Ladder24 layers get louder, up to 6 dB; at resonance knob 127 the mean level gap grows from -0.2 to -2.2 dB ([synth-ladder-makeup](../research/synth-ladder-makeup.md)).

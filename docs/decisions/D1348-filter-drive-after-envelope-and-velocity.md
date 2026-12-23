### D1348. Filter Drive runs after the amp envelope and velocity

- **Status:** proposed 2026-12-23 (decided when the PR is merged)
- **Decided by:** task from the coordinating session of the repository owner's synth work; the merge decides.
- **Context:** [D1271](D1271-filter-drive-opt-in.md) placed the opt-in Drive stage before the envelope without audio evidence.
- **Decision:** under `--synth-filter-drive` the envelope and key velocity multiply the signal before the stage; the layer level, voice gain and filter type factor stay after it. The switch stays opt-in.
- **Why:** in the LLE the Drive ratio returns to its small-signal value as a note decays and at low velocity, and does not move with the layer level ([synth-filter-drive](../research/synth-filter-drive.md)).
- **Alternatives:** keep the old order (refuted). Move the filter type factor in front too (not measured).
- **Impact:** default renders unchanged. Renders with the switch change during attack, decay, release and on soft notes.

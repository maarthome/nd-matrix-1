### D1334. Stage Unison plays lane y of MULTI and SUPER

- **Status:** proposed 2026-12-23 (decided when the PR is merged)
- **Decided by:** task from the coordinating session of the repository owner's synth work; the merge decides.
- **Context:** under `--synth-stage-unison` ([D1260](D1260-stage-unison-opt-in.md)) MULTI and SUPER computed lane x only, so they stayed mono while the single-oscillator stages were stereo.
- **Decision:** the word-fed MULTI and SUPER stages write both lanes, `y = P[-15 + 4j] s_y + P[-14 + 4j] s_x`, and the voice passes lane y on only under the switch with Unison above 0. The lane start phases are not changed.
- **Why:** it is the routing of the stage models checked against the oracle on both lanes, and MULTI widths then follow the LLE ([synth-stage-unison](../research/synth-stage-unison.md)).
- **Alternatives:** a new switch (rejected: the existing one already means Unison on stage waves). Start lane y on lane x's phases to narrow SUPER (rejected: an ASSUMED value chosen to match a freshly booted oracle, which says nothing about free running voices).
- **Impact:** renders with `--synth-stage-unison` change on MULTI and SUPER at Unison 1 to 3. Default render byte-identical. SUPER stays 6 to 20 dB wider than the LLE, mostly from the start phases.

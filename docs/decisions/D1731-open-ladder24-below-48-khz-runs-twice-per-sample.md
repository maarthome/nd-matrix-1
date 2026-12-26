### D1731. A Ladder24 open past a 44.1 kHz host's ceiling runs twice per sample

- **Status:** accepted 2026-12-26. Follows D1600, and replaces its rejected alternative "oversample the Ladder24 at 44.1 kHz".
- **Decided by:** the W18 synth filter session, on the orchestrating session's request for `ns4-7l7r`; listed for the owner's review.
- **Context:** F "ScissorSplit Whl" read -3.0 dB at 44.1 kHz against its own 48 kHz render ([host-rate-census](../research/host-rate-census.md) section 7). Its Ladder24 cutoff is above the 21.6 kHz ceiling of a 44.1 kHz host, below the 23.5 kHz of a 48 kHz one.
- **Decision:** when the cutoff is above `0.49 fs` and `fs < 48000`, the ladder takes the coefficients of `2 fs` and steps twice per host sample (input held, second output kept). No flag. Hosts at 48 kHz and above never take the path.
- **Why:** the hardware has one rate, so a sound that depends on the host rate is wrong (D1600). Of 165 synth and mixed programs at 44.1 kHz, 8 change; the one over 3 dB goes to -1.2 dB and the others move 0.17 dB of level at most.
- **Alternatives:** oversample every Ladder24 below 48 kHz (rejected: moves 21 programs, some bands by 1.8 dB further from 48 kHz); leave it (rejected: it was the one program over the limit); a windowed sinc converter around the ladder (rejected: latency and cost for one program).
- **Impact:** hosts below 48 kHz only, and only while the cutoff is past their ceiling: the ladder costs twice as much there. The held input is an ASSUMED converter shape. Code: `synth/fw_filter.rs`, `synth/fw_ladder.rs`. Spec: [synth-engine](../specs/synth-engine.md) 4.1.

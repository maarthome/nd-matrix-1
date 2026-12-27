# Firmware validation progress

- **Checked:** 2026-12-27.
- **Sources:** [feature-gap-census](feature-gap-census.md), the open pull requests on that date, and the notes linked in the table.
- **Question:** for each assumed or unmodelled feature, in order of factory programs affected, has it been checked against the firmware or the LLE?

Status: `verified` (checked against ARM / SHARC or the LLE with a runnable check), `open PR` (another session's pull request covers it; its files were not edited), `not decidable` (with the reason), `not started` (nothing done in this work; the row's own evidence column in the census still applies).

| # | Census id | Programs | Status | Note |
|---|---|---|---|---|
| 1 | `fx.reverb.multi_bounds` | 325 | not decidable | [D1243](../decisions/D1243-reverb-signed-bounds-opt-in.md): what the chip reads past the flagged addresses is not decidable on the simulator or LLE; needs a hardware capture |
| 2 | `synth.envelope.attack` | 289 | verified | the default already matches; no flip ([synth-amp-env-lle](synth-amp-env-lle.md)) |
| 3 | `piano.level_slew` | 272 | not started | |
| 4 | `piano.release` | 272 | open PR | #1760 and the piano release session |
| 5 | `piano.pedal_noise` | 240 | open PR | #1763 (fitted to a recording, not firmware) |
| 6 | `synth.filter.cutoff` | 233 | open PR | #1743 |
| 7 | `piano.string_res` | 223 | not started | |
| 8 | `synth.filter.env_amount` | 164 | open PR | #1743 |
| 9 | `fx.delay.line` | 155 | not started | effects session; #1748 covers the LLE delay path |
| 10 | `synth.sample.pitch` | 119 | open PR | #1769 |
| 11 | `fx.comp.order` | 117 | not started | |
| 12 | `synth.lfo.shape` | 105 | open PR | #1678 |
| 13 to 45 | | 95 or fewer | not started here | rows 14, 18, 20, 21 are in #1595; rows 23 in #1799 and #1568; rows 26, 28, 44, 45 in #1769 |

The manual cross-check gaps and the `ASSUMED` / `EMPIRICAL` tags outside these rows were not started. Several open PRs (#1780 to #1787, #1795, #1796, #1801) are re-checking `VERIFIED` tags.

## Implications

- The largest open rows without another owner are 3, 7, 9 and 11.

## Follow-ups

- Update the census rule for row 2 after #1595 and #1769 merge.

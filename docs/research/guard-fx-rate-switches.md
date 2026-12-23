# Guard numbers for `--fx-mod-call-rate` and `--fx-delay-fb-rate`

- **Checked:** 2026-12-23 (`main` @ `17a7aef03`)
- **Sources (local, never committed):** the 17 Part A clip segments, the factory backup v1.66 and the v1.66 OS update file; `tools/synth_validate.py run`, variant `strip+st+tbl`, one `ns4` build with the flags added.
- **Question:** what do the two switches (D1215, D1219) do to the D22 guard score?

## Result

Mean score over 17 clips, lower is better.

| Build | Mean | Change | Clips whose render changes |
|---|---|---|---|
| both off | 3.4806 | | |
| `--fx-mod-call-rate` | 3.4765 | -0.0041 | 3 |
| `--fx-delay-fb-rate` | 3.4835 | +0.0029 | 3 |
| both | 3.4794 | -0.0012 | 5 |

| Clip | Off | Mod call rate | Delay fb rate |
|---|---|---|---|
| `mega_line` | 2.91 | 2.85 | 2.91 |
| `horizon_whl` | 1.43 | 1.41 | 1.43 |
| `sine_pluck` | 8.28 | 8.29 | 8.28 |
| `sci_fi_80s` | 1.88 | 1.88 | 1.93 |

`mega_line` moves most under the mod call rate: presence -2.93 to -1.77 dB, brilliance -1.88 to -2.83 dB.

## Implications

- Neither switch moves the score by more than a few thousandths. The guard does not argue for or against either default.
- The clips do not isolate an LFO rate or the delay feedback filter, so they cannot confirm the firmware rates against the hardware.

## Follow-ups

- The default is decided with the firmware evidence of D1215 and D1219. The 384-program sweep was not run for these two switches.

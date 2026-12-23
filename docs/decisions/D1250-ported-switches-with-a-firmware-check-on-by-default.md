### D1250. Ported switches with a firmware check are on by default

- **Status:** proposed 2026-12-23
- **Decided by:** the repo owner (2026-12-22: "pode ligar por padrao o que ja esta portado", limited by an earlier rule of the same owner to what is validated against the firmware or the LLE). The list below is the implementing agent's and the owner reviews it with the pull request.
- **Context:** several ports were opt-in only because no owner approval existed when they were written. Others are opt-in because evidence is missing. The D22 / D136 guard compares renders before and after. The third batch ([D1284](D1284-every-verified-switch-is-the-default.md)) left `--fx-delay-fb-rate` and `--fx-mod-call-rate` for a separate pull request: this one.
- **Decision:** the seven switches below are on by default. Each has its own opt-out and `--legacy-all` covers all of them (`render_opts_ported.rs`).

| Switch | Opt-out | Firmware check | Still ASSUMED |
|---|---|---|---|
| Mod 1 / Mod 2 call rate (D1215) | `--legacy-mod-call-rate` | oracle | no hardware recording |
| Delay feedback filter rate | `--legacy-delay-fb-rate` | words and unit rates | |
| Synth Amp EQ routine (D1179) | `--legacy-eq-unit-calls` | install rows and oracle | piano unit words, as in the old default |
| Synth glide law | `--legacy-glide-law` | ARM and DSP run | only Analog layer A probed |
| Arp accent law | `--legacy-arp-accent-law` | run | the first note after a key press |
| Fixed Osc Ctrl on WAVE / PURE pulses | `--legacy-fixed-osc-ctrl` | stage listings | no second writer of the word was searched |
| Vox key queue (D1104) | `--legacy-vox-key-queue` | ARM, 127 of 127 | drain phase of the queue, as in the old default |

Three of these differ from D1284, which did not flip them. Its own rule decides here: a flip must add no new `ASSUMED` part that shapes the sound, and assumptions the old default already carried do not count.

| Switch | D1284 reason | Why it is on here |
|---|---|---|
| `eq_unit_calls` | the synth unit's own words are not wired | the old default used the same piano words, on the wrong routine. Computed from the words, the worst error against the synth unit goes from 17.8 dB to 0.9 dB with bass and mid fully cut ([fx-eq-words](../research/fx-eq-words.md) s8); no synth unit oracle run |
| `vox_key_queue` | drain phase `ASSUMED` | the old default used the same drain phase; the order and ticks are what changes, and they match the ARM in 127 of 127 cases |
| `synth_fixed_osc_ctrl` | listed with the fitted or not run switches | the two stage listings never read the word and the pulse width word is a run result ([synth-osc-ctrl-fixed](../research/synth-osc-ctrl-fixed.md)) |

Left off:

| Switch | Reason |
|---|---|
| `synth_sustain_pedal` | ARM note-hold logic untraced; the one clip measured got worse (1.42 to 1.68, D97). Plugin and windowed app already run it (D97a). |
| `synth_fw_env_law`, `fw_adr_law` | regression on hardware clips (D327, D223) |
| `delay_line` | bus scale ASSUMED; repeats up to +7.6 dB |
| `delay_analog_fw` | bus scale ASSUMED; time glide ASSUMED outside the organ unit |
| `delay_fb_chorus`, `delay_fb_space` | colour the dry note, against the manual; no hardware recording; `space` adds one clipping program |
| `piano_key_up` | unit mapping ASSUMED |
| `piano_unison` | pan law and channel order not measured |
| `piano_dyn_comp` | evidence is absence in the LLE only (D450, D1226) |
| `piano_timbre_gain` | class family map EMPIRICAL |
| `synth_stage3` | cutoff unit ASSUMED; worse on its only clip |
| `compressor_first` | position ASSUMED |
| `mod1_clock` (A-PAN / TREM under Master Clock, D1170) | where the clock word starts is ASSUMED (the same reason as in the third batch, pull request 1284) |
| `compressor_response` | polarity ASSUMED |
| `sample_pitch_fw` | regression in the D1158 batch; root and sample rate fields ASSUMED |
| `synth_fm_unison`, `synth_fw_fm` | built on a placeholder FM voice; level and depth not validated |
| `chorus_ext40` | CPU: about six times the f32 port for a difference below -80 dB (D1152) |
| `synth_octave_limit` | split keyboard not measured |
| `mod1_unit_calls` | pass structure ASSUMED |
| `lfo_unipolar`, `piano_stream_edges`, `synth_cab`, delay `vibe` and `flam`, `stage_unison` | merged while this was prepared; reviewed in a follow-up pull request |
| `to_rotary_no_drive` | hardware behaviour ASSUMED |
| `piano_slew` and the piano chain | the owner listened on 2026-11-15 and preferred the default. The owner may reconsider. |
| SHARC+ reverb bounds (`--fx-reverb-sharc-bounds`) | on hold at the owner's request (relayed 2026-12-23) while the reverb capture is investigated: the captured multi-tap words may be missing inputs, so which tail is right is open |

- **Why:** each switched port does what the firmware does, up to the ASSUMED parts named, and the guard shows no new clipping, silent or non-finite program.
- **Alternatives:** flip everything ported (rejected: the owner's limit to validated behaviour); flip nothing until hardware clips exist (rejected: the owner has no keyboard, and these ports were checked against the firmware).
- **Impact:** default renders change. Guard numbers are in the pull request. The 17-clip `synth_validate.py` mean is pending: the hardware clips exist only on the owner's computer. Specs: [effects-and-routing](../specs/effects-and-routing.md), [synth-engine](../specs/synth-engine.md), [organ-engine](../specs/organ-engine.md).

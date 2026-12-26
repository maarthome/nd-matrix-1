# The SMP post stage gates: an ARM job opens them on a sound change and closes them again

- **Checked:** 2026-12-26, OS v1.66, `main` at `5a650d32`, release build.
- **Sources (local, never committed):** OS v1.66 update file and factory backup; an `NS4_LLE_DIR` image directory ([native-vs-lle-full-sound](native-vs-lle-full-sound.md) s6); ARM listing (capstone, scratch only).
- **Question:** what opens the gate words `0x9403E`, `0x94042`, `0x94046`, `0x9404A` again after the settle job of [golden-audio](golden-audio.md) s22 (OQ50, `ns4-d83b`, `ns4-87q2`)?

Tags per `.agents/rules/provenance-in-code.md`.

## 1. Short answer

| # | Finding | Tag |
|---|---|---|
| 1 | The "settle job" is one state of a per piano core **gate job** (object at `[core + 0x390]`, four of them). Any sound change asks it to open the gate (`0xC00B0308`); it writes `1.0` at once and `0.0` about 45 ms later | VERIFIED (test, listing) |
| 2 | A piano select therefore opens the layer's gate with **no stand-in**. A piano bound after the boot's own job has run (ticks 418 to 442) is audible; the harness binds at tick 200, before it, so the boot job closes the gate the select had opened | VERIFIED (test); EMPIRICAL (engine runs, s3) |
| 3 | A MIDI note does not open or close any gate | VERIFIED (test) |
| 4 | A note played more than about 45 ms after the last sound change meets a closed gate, and that is the normal playing state: **a gate is a filter bypass crossfade, not a mute** (s7). 1.0 passes the layer's voice mix, 0.0 passes the IIR accelerator's output. The LLE was silent only because the accelerator is off by default. With `NS4_LLE_IIR_ACCEL=1` a note sounds with no bus tap and no gate write | VERIFIED (runs, s7) |

## 2. The job

`0xC00B0308` (request): if the job is applying (state 1 or 3) it calls the apply method; if it is idle (state 2) and not held it arms the timer at `[job + 0x18]` with 30 units and writes `1.0` through `0xC021C0A4(layer, 1.0)`.

| Step | Tick (bind at 600) | What | Tag |
|---|---:|---|---|
| Boot | 418, 426, 434, 442 | `0.0` to `0x9403E`, `0x94042`, `0x94046`, `0x9404A`, one job per core 0 to 3 (timer armed by the constructor at ticks 51 to 75, 15 units) | VERIFIED |
| Select | 600 | `1.0` to `0x9403E`, 30 unit timer armed | VERIFIED |
| +722 ticks | 1322 | timer expires: DSP write `DM(0x94213) = 0x94213`, state 3, 15 unit timer | VERIFIED |
| +1082 ticks | 1682 | `0.0` to `0x9403E`, state 2 | VERIFIED |

A timer unit is about 24 census ticks, and a tick is about 1/24,000 s ([lle-layer-level-parity](lle-layer-level-parity.md)), so 45 units are about 45 ms (ASSUMED from those two facts, not measured on a clock).

The program and piano handlers bracket a load with the job's **hold** byte: `0xC011EFF8` and `0xC011FABC` store 1 to `[job + 0x10]` (inline, so the hold method `0xC00ABF48` is never called), then `0xC00B0308`, and `0xC011F030` clears it and sends the same `0x94213` word. While held, the expiry does not write `0.0`. The enable byte `[job + 8]` is a constant 1 (constructor `0xC00C125C`), so no board stub turns the close off.

The SMP does not change the `0x94213` word or the gates on its own (probe `smp:0x94213:4`, `smp:0x9403E:10`): EMPIRICAL, one run each.

### 2a. Two things ruled out (2026-12-26, later)

| Question | Result | Tag |
|---|---|---|
| Can the closing value be a setting that the harness leaves at 0? | No. The expiry calls the write method (vtable slot `+0x58`, `0xC00B24DC`) with `r1 = 0` set by `mov` at `0xC00ABB04`, and its per layer cases pass `mov r1, #0` to `0xC001FFE4` (`0xC00ABBE0..0xC00ABC1C`). No load feeds the value | VERIFIED (listing of the v1.66 ARM image) |
| Does the SMP code address `DM(0x94213)` directly? | No literal DM access to `0x94210..0x9421F` in `0x1C0000..0x1C4000`. A pointer or DMA access is not excluded | VERIFIED (`sharc-disasm` listing of the SMP image), negative result |

So the next step is still a writer or a route outside this job. Changing how the job ends is not supported by the listing.

## 3. Engine runs

`lle_engine_run`, firmware routing, Boxxx piano layer alone, effects off, 4,000 ticks, note 60 velocity 100, note off 1,100 ticks later, probe `smp:0xB2000:40` (SMP transmit ring), no `--smp-gates`. EMPIRICAL (one run per row).

| `--library-bind-after` | Note tick | Extra write at tick 1,000 | Ring peak |
|---:|---:|---|---:|
| 200 | 1,500 | none | 0.000000 |
| 200 | 500 | none | 0.002823 |
| 600 | 700 | none | 0.064757 |
| 1,000 | 1,100 | none | 0.064711 |
| 600 | 2,000 | none | 0.000041 |
| 200 | 1,500 | `0x9403E = 1.0` | 0.136262 |
| 200 | 1,500 | `0x94040 = 1.0` (the gate's ramp state, [piano-bus-convention](piano-bus-convention.md) s2b) | 0.000001 |
| 200 | 1,500 | `0x94042`, `0x94046` or `0x9404A` `= 1.0`, one at a time | 0.000000 |

Layer A needs `0x9403E` alone. The peaks of the rows without a write are lower because the job closes the gate during the held note.

## 4. Mixed programs on current main (`ns4-87q2`)

`lle_layer_parity.py run --mixed-piano` on `Boxxx` (24,000 ticks, note off 16,000): the dry LLE level of the whole program differs from the power sum of its solo layers by -0.01 dB (piano -37.4 dB). So piano and synth do run in one LLE with the stand-in of #1575; without it the ring peak is 0 (row 1 above). EMPIRICAL.

## 5. Piano level without the bus tap, three families (2026-12-26, bean ns4-d83b)

From [data/piano-only-post-stage-1225.csv](data/piano-only-post-stage-1225.csv) ([lle-mixed-program-piano](lle-mixed-program-piano.md) s7: firmware routing with the `--smp-gates` stand-in, no `SMP_BUS_TAP`, note 60, one run each; not re-run here). `gap` is native minus LLE wet level; `relative` subtracts the run's median dry gap, because the absolute LLE scale is unknown. EMPIRICAL.

| Family | Program | Native dBFS | LLE dBFS | Gap dB | Relative dB |
|---|---|---:|---:|---:|---:|
| Grand | Astoria Grand | -19.0 | -32.4 | 13.4 | -2.2 |
| Upright | Felt Upright | -16.6 | -30.6 | 14.0 | -1.6 |
| Electric | Classic Wurly | -18.9 | -33.1 | 14.2 | -1.4 |

The three agree within 1 dB of each other. [piano-level-decomposition](piano-level-decomposition.md) finds the default native level within 3.4 dB of six hardware clips (grands and uprights), so on these three the LLE's level relative to its own run is consistent with that; it says nothing about the absolute scale (`ns4-gf6r`).

## 6. Playing does not ask for the open (2026-12-26, bean ns4-d83b)

`tests/smp_gate_job.rs` now sends, after the job has closed the gate: note on, CC 64, CC 66, CC 1, CC 11, channel pressure, pitch bend, note off and a second note on, 60 ticks apart. None writes a gate word; 48 other writes reach the SMP in the same window (one run, `main` at `4c90019c`). VERIFIED (test).

The request `0xC00B0308` has five direct `bl` or `b` callers in the ARM code below `0x279000`:

| Call site | In function | What that function is |
|---|---|---|
| `0xC00A3EC4`, `0xC00A40F8` | `0xC00A398C` | the select's activation ([ffs-mount](ffs-mount.md) s8) |
| `0xC00C07F8` | `0xC00C07D8` | a helper with 17 call sites, all in `0xC011EC2C` |
| `0xC011F000`, `0xC011FAC4` | `0xC011EC2C` | the program and piano handlers of section 2 |

No direct caller is on the MIDI note path. VERIFIED (scan of the branch words). The job class also has virtual methods that write `1.0` ([golden-audio](golden-audio.md) s22, event types 12 and 16); a virtual call cannot be listed by this scan, and no run has recorded one while playing.

## 7. A gate is a crossfade: nothing has to re-open it (2026-12-26, bean ns4-d83b)

Read from the post stage (SMP `0x1C0918..0x1C0A70`, `sharc-disasm` on the local image; no listing is committed). With `x` the layer's voice mix, `y` the IIR accelerator output of the same layer ([smp-iir-accelerator](smp-iir-accelerator.md) s2) and `g` the one-pole smoothed gate (`state = 0.99 state + 0.01 gate`, [piano-bus-convention](piano-bus-convention.md) s2b), the stage computes `g x + (y - g y)`. The ARM's job therefore bypasses the filter for about 45 ms while a sound change reloads its coefficients, then returns to it (the purpose is ASSUMED; the arithmetic is checked below).

`lle_golden --scenario smp-key --ticks 4000`, OS v1.66, one run per row, note at tick 500. EMPIRICAL unless tagged.

| Program | Accelerator | SMP read at | Gate at the note | Result | Tag |
|---|---|---|---|---|---|
| `Astoria Grand` | off | `0x9404E` (stand-in) | closed | held RMS -24.29 dBFS | EMPIRICAL |
| `Astoria Grand` | off | ring | closed | silent | EMPIRICAL |
| `Astoria Grand` | on | ring | closed | held RMS -24.43 dBFS; every 250 frame peak within 0.5 dB of the stand-in run | EMPIRICAL |
| `Classic Wah Clav` | on | ring against `0xB2053` (filter output) | closed | residual -114 dB, gain 1.0000 | VERIFIED |
| `Classic Wah Clav` | on | ring against `0xB2033` (filter input) | closed | residual -9 dB | VERIFIED |
| `Classic Wah Clav` | on | ring against `0xB2033`, left channel | `DM(0x9403E) = 1.0` written at tick 460 | residual -47.5 dB, gain 1.0008 | VERIFIED |

The right channel of the last row does not follow (residual -2 dB), also with a second write to `0x9403F`. Not explained: the ARM's own open writes `0x9403E` only.

What this changes:

- The golden harness reads the ring, with no bus tap, when the accelerator is on (`golden::fw::smp_tap_from_env`). Without the accelerator nothing changes.
- `--smp-gates` holds the gate open, so it plays the **unfiltered** voice mix. Levels measured with it, or with the `0x9404E` tap, are before the rocker filter.
- Section 3's silent rows and section 4's `ring peak 0` are runs without the accelerator.

```bash
NS4_LLE_IIR_ACCEL=1 cargo run --release -p nord-tools --bin lle_golden -- \
  --dir DIR --scenario smp-key --ticks 4000 --write --pins pins.txt --wav out
```

`DIR/arm/eeprom-piano.bin` and `piano.npno` as in [golden-audio](golden-audio.md) s22. Add `NS4_LLE_SMP_TAP=B2053,f` or `B2033,f` for the comparison rows, and `NS4_LLE_DSP_MESSAGES` with `460:1:4:0x9403E:0x3F800000` for the last row.

## Reproduce

```bash
NS4_LLE_DIR=DIR cargo test --release -p nord-lle --test smp_gate_job -- --nocapture
```

`DIR` is the image directory of [native-vs-lle-full-sound](native-vs-lle-full-sound.md) s6. The test serves a synthetic piano file.

## Implications

- The gate is not a missing recall event: the firmware opens it on every sound change and closes it itself, and closed is the playing state (s7). The missing piece was the accelerator.
- `--library-bind-after` below about 450 loses the select's own gate write to the boot job.

## Follow-ups

- Whether the live LLE should run the accelerator by default and drop `--smp-gates` (owner; D1275 keeps it opt-in).
- Why the right channel does not follow the written gate (s7).
- What the SMP does with `DM(0x94213)`.

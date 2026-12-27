# Open bean items run on a Windows desktop

- **Checked:** 2026-12-26, tree `aae1aef42`
- **Host:** AMD Ryzen 9 5900XT (16 physical, 32 logical cores), Windows 11. The machine was in interactive use: every timing here is **indicative** (background load 10 to 70 % of all CPU).
- **Sources:** local OS v1.66 images, factory bank v1.66, the Part A demo video, six local lesson clips, local board photos (none of them committed).
- **Question:** what do the open items that need local files or real hardware say?

## 1. Filter gap on the 17 clips (ns4-fcg1, ns4-shrk)

`tools/synth_validate.py`, variant `strip+st+tbl`, lower is better. The six lesson clips take no filter-law key, so the factor reaches only the 11 Part A clips.

| Columns | Extra flags |
|---|---|
| base | none |
| law | `--synth-filter-law 1.0` |
| law+env | `--synth-filter-law 1.0 --synth-fw-env-law` |
| env | `--synth-fw-env-law` |

Scores, with presence error in dB in brackets where it moves:

| Clip | Filter, cutoff, resonance | base | law | law+env | env |
|---|---|---:|---:|---:|---:|
| lead_smooth | LP24, 370 Hz, 0.54 | 0.93 (-1.4) | 4.27 (-9.5) | 1.69 (-1.9) | 3.56 (-1.7) |
| pad_silk | LP12, 294 Hz, 0.10 | 2.09 (-0.9) | 3.71 (+5.9) | 5.92 (+10.9) | 3.61 (+5.5) |
| mega_line | LP12, 1.2 kHz, 0.13, no filter envelope | 4.29 (-6.3) | 7.43 (-11.0) | 7.43 | 4.29 |
| horizon_whl | LP24 / LP24 / LP12, 98 to 554 Hz | 2.35 (-1.5) | 5.69 (-9.6) | 3.54 (-4.1) | 3.47 (+1.9) |
| sweep_12db | LP12, 65 to 147 Hz, 0.76 to 0.90 | 3.52 (-6.6) | 5.02 (-5.2) | 3.87 (-5.9) | 2.77 (-5.0) |
| sine_pluck | LP12, 185 Hz, 0.14 | 11.76 (-35.2) | 14.61 (-40.5) | 13.60 | 11.66 |
| lead_crunch | LP12, 622 Hz, 0.43, drive | 0.85 | 0.76 | 0.68 | 0.73 |
| leaky_stabs | Ladder24, 2.5 kHz | 1.33 | 1.31 | 1.31 | 1.33 |
| phat_3osc | Ladder24, 13 kHz | 1.21 | 1.13 | 1.13 | 1.21 |
| sci_fi_80s | Ladder24, 1.5 kHz | 1.46 | 1.68 | 1.68 | 1.46 |
| filter_bank | band-pass, 165 Hz to 1.3 kHz | 2.87 | 2.86 | 2.76 | 2.66 |
| ag_zap_saw | lesson clip | 9.30 | 9.30 | 9.61 | 9.61 |
| ag_blip_saw / square | lesson clips | 5.31 / 3.29 | same | same | same |
| ag_supersaw 0 / 3 / 10 | lesson clips | 6.07 / 5.56 / 4.93 | same | same | same |
| **mean of 17** | | **3.948** | **4.878** | **4.611** | **4.207** |

Findings (EMPIRICAL):

- The whole loss of the chip factor is in six LP12 / LP24 clips. Ladder24 and band-pass clips move by 0.22 or less.
- The six are not one failure. Without the envelope law, five of them lose presence (darker) or stay dark, and `pad_silk` turns brighter.
- The firmware envelope law recovers most of `lead_smooth` and `horizon_whl` when the chip factor is on. The same law overshoots on `pad_silk`, and without the chip factor it makes `lead_smooth`, `pad_silk` and `horizon_whl` worse.
- `mega_line` has no filter envelope, so no envelope law can explain its 3.14 loss. Its cutoff (knob 77, 1.2 kHz) is the clearest single case to study: cutoff, unison SuperSaw level or drive, with no envelope involved.

Not explained: why the instrument is brighter than the chip-factor render on `mega_line` and `sine_pluck` (the latter is far from the hardware in every column). This is the root cause both beans still ask for.

## 2. LLE gate timings (ns4-lle9)

`lle_gates --indicative`, pinned to one logical core at high priority. Without `--indicative` the tool refused 40 of 40 attempts over 75 minutes (load above its 10 % limit). Message script: the 912 ORG load messages, with the stub line `0 0x3e021 1` first; the PNO core used the same script, which is not the PNO workload of the design.

| Core | Engine | median us | p99 us | against 46.08 us |
|---|---|---:|---:|---:|
| ORG Core2 | interp | 319.8 | 450.2 | 6.9x over |
| ORG Core2 | uop | 162.2 | 240.5 | 3.5x over |
| PNO Core2 | interp | 318.8 | 473.1 | 6.9x over |
| PNO Core2 | uop | 164.1 | 208.8 | 3.6x over |

- G3 (ORG pass at most 115 us) reads 162.2 us and G3-RT (at most 59.9 us) reads 162.2 / 164.1 us: both fail by a wide margin even allowing for load. No AOT tag was built, so the G3 speedup gate is `n/a`.
- Counts, which load does not change: G2 passes on both cores (uops per step 1, fast share 0.955, interpreter share 0.045, no slow exits, maintain calls or self-modifying code). K3 fails: 326,441 and 326,547 modeled cycles per pass against 290,000.

ARM0 six-phase tick (tick budget 1000 us), p99 over every tick and worst tick of the worst run:

| Insns per tick | predecode p99 us | sb p99 us | sb max us | sb over predecode (ticks without a trace build) |
|---:|---:|---:|---:|---:|
| 200,000 | 922 | 1183 | 3336 | x0.93 |
| 300,000 | 1341 | 1644 | 3080 | x0.93 |
| 456,000 | 436 | 462 | 4295 | x0.97 |

ARM G2 (`sb` at least x1.35 over `predecode`) is not met: tier 2 is no faster than the predecoded loop on this host. The heavy-tick gate (every tick under 1 ms) is not met.

## 3. Board photos: oscillators (ns4-lla5, ns4-cdes)

**This pass read no crystal or oscillator marking with confidence in any NS4, NP4 or NS3 photo.** [more-recordings](more-recordings.md) (merged while this ran) reads `24.00x` on the Stage 4 `Y1` of `658772516_*.webp` (EMPIRICAL, low confidence); the two faint lines seen here at the same spot do not confirm or contradict it. Positions are pixels of the named file.

| File | Part | Position | Seen |
|---|---|---|---|
| `658772516_*.webp` (NS4) | `Y1`, gold lid, below right of the AM1705 | (515, 1340) | two faint lines |
| `658431218_*.webp` (NS4) | gold SMD part right of the AM1705, probably `Y1` | (1395, 945) | not legible |
| `657785317_*.webp`, `658528696_*.webp` (NS4, "Moderkort NS4 0.95") | metal crystal beside `U57` (designator uncertain) and a small four-pad `Y2`, analog output side | (250, 1354), (270, 1367) in the first | not legible |
| `c0840e60-*.jpg` (NP4) | small metal can `U53` beside `TP4` | (100, 1030) | not legible |
| `others/nord-stage-3.jpeg` (NS3 1.21) | `Y1` by the AM1705 lower right corner; `Y2` beside `U57` | about (1405, 3399), (684, 676) | lids blank or unreadable |

The audio clock crystal stays open: [audio-clock](audio-clock.md) keeps 22.222 MHz as ASSUMED.

Chip markings that are legible:

- NS4 `658431218_*.webp`: the DSP under the DC-DC module reads "ANALOG DEVICES ... 21571 ... -4 ... 2.1-0.0 ... SHARC". This is a clearer reading than the one in [sharc-chip-identity](sharc-chip-identity.md) s3. The AM1705 reads `AM1705DPTP4 YF-32CGLDW G4 30 538 PTP`.
- NP4: two `ADSP-21489 KSWZ-4B` and `AM1705DPTP4 YF-85A6C8W G4 30 538 PTP`.
- NS3: `ADSP-21489 KSWZ-4B`, `3923853.1B-0.2`, date code `#1730`; SDRAM `48LC16M16A2 -6A`.

The chip table of [hardware-architecture](hardware-architecture.md) (line 24 and s3) still states a 24.576 MHz crystal for the Stage 4. No photo supports that figure and [audio-clock](audio-clock.md) reads the clock differently. Left unchanged here.

## 4. Thread scaling of `lle_engine_run` (ns4-tqci)

B3 program ("B3 Chords n Solo" in a blank EEPROM store), 6000 ticks, one note. Three rounds per cell, `--runs 1`, no pinning. Median wall seconds, [min..max].

| Routing | Engine | 1 thread | 2 | 4 | 8 |
|---|---|---:|---:|---:|---:|
| firmware | interp | 13.12 [12.48..19.12] | 10.22 [9.61..15.79] | 8.88 [8.36..12.60] | 11.76 [9.51..12.82] |
| firmware | uop | 8.41 [8.34..11.22] | 6.63 [6.55..10.43] | 7.94 [6.19..9.39] | 9.21 [8.90..9.67] |
| default | interp | 16.67 [15.28..17.59] | 11.03 [10.46..11.95] | 8.19 [6.69..8.51] | 8.43 [7.50..8.60] |
| default | uop | 11.10 [8.24..12.20] | 7.45 [4.74..7.72] | 4.65 [4.20..6.40] | 4.35 [4.34..6.32] |

Independent one-thread processes started together (median wall seconds of each process):

| Routing | Engine | 1 alone | 2 at once | 4 | 8 |
|---|---|---:|---:|---:|---:|
| firmware | interp | 13.12 | 19.44 | 20.13 | 20.57 |
| firmware | uop | 8.41 | 9.84 | 11.51 | 12.64 |
| default | interp | 16.67 | 17.85 | 20.02 | 22.35 |
| default | uop | 11.10 | 9.19 | 9.56 | 12.82 |

- **Digest:** one per routing across all thread counts, both engines and every side-by-side process (`60a4cb316f167314` firmware, `1d2d533f5e7020ed` default).
- **Best median speedup:** firmware 1.48x (`interp`, 4 threads) and 1.27x (`uop`, 2 threads); default 2.0x (`interp`, 4) and 2.6x (`uop`, 8). Firmware routing gets slower from 4 to 8 threads.
- **Ceiling** from the one-thread per-node times: the wave chain `pno1 + max(pno2, org1, org2) + max(sy, smp) + max(fx1, fx2)` allows 1.79x (`interp`) and 1.64x (`uop`); `pno1` alone would allow 3.7x and 3.0x. The wave chain is the one [threaded-bus](threaded-bus.md) s6.2 gives for firmware routing; default-routing runs exceed it, so it does not bound that configuration.
- **Not a verdict.** The host was loaded (27 to 59 %) and the ranges are wide, so D1469 and the spec are unchanged. The ns4-tqci criterion for a dedicated host stays open.

## 5. Wake-up latency of `rt_sched` (ns4-rtsc)

`rt_sched::latency::measure_wakeup` from a throwaway harness (not committed), release build, one publisher and one spinning waiter, five rounds per cell, one process per run. Nanoseconds, median of the five runs [min..max]. The timer step is 100 ns.

| Gap | Policy | p50 | p90 | p99 | p99.9 | max |
|---|---|---:|---:|---:|---:|---:|
| 46 us, 100,000 samples | off | 100 | 400 | 900 [200..1100] | 43,900 [5,100..50,100] | 397,000 |
| | on, unpinned | 100 | 200 | 600 [100..900] | 9,800 [4,900..32,400] | 149,400 |
| | on, pinned | 100 | 100 | 100 | 2,800 [2,500..3,000] | 321,800 |
| 1 ms, 5,000 samples | off | 100 | 100 | 900 [600..4,300] | 12,900 [3,700..73,900] | 126,300 |
| | on, unpinned | 100 | 100 | 1,200 [500..2,300] | 9,400 [4,900..113,800] | 115,400 |
| | on, pinned | 100 | 100 | 100 | 2,600 [2,300..3,300] | 37,600 |

- EMPIRICAL (this host, background load about 40 %): pinning gives the gain. p99.9 falls about 16x at a 46 us gap and 5x at 1 ms; unpinned high priority helps less and less reliably. The worst sample stays in the hundreds of microseconds (up to 1.67 ms unpinned) with any policy.
- Every step (priority class, thread priority, MMCSS, affinity) reported done, unelevated.
- **Caveat:** pinning put the two threads on logical processors 2 and 3, SMT siblings of one core on this CPU. That is the shortest possible hand-off; threads on different cores will read higher.

## 6. Groups and effects in local `.nki` files (ns4-zgmb)

Existing tools only (`nki_lz.py`, `nki_zones.py`, `nki_groups.py`), plus a throwaway probe of the bytes after each identifier.

| File (size) | Decompress | Zones | Groups |
|---|---|---:|---:|
| Ultimate Pianos 2.1.1 (Full), 1,159,731 bytes | ok, 10,954,352 bytes | 26,615 (names 0 matched: all "other") | 181 |
| Ultimate Pianos 2.1.1, re-saved export, 1,003,776 bytes | ok, 12,194,606 bytes | 26,615 (26,405 matched) | 181 |
| Ultimate Stage Pianos HD, 413,926 bytes | **fails**: copy offset 3617 before stream start at 2227 | n/a | n/a |
| Ultimate Stage Pianos My HD, 413,420 bytes | **fails**: the same at 2280 | n/a | n/a |

- Both Ultimate Pianos files hold the same 25 parameter and modulator identifiers, 270 slots per group.
- The 4 bytes right after an identifier differ between groups in only four slots (two of them not plausible floats). Envelope times, modulation amounts and effect values are therefore not stored directly after their names; the layout is still unknown.
- No `ir_samples` or `convolution` ASCII string occurs; `ir_` occurs 15 times as UTF-16 (not followed up).
- Two follow-ups: the Stage Pianos files need another stream layout in `nki_lz.py`, and the value records need a decoder with tests (code, so out of this notes-only change). The criterion stays open.

## 7. LLE against the hardware clips (ns4-axzd)

`tools/hw_compare.py` on the four segments of `hw_compare_segments.json`, one boot image per program (`make_program_eeprom.py -`). A throwaway wrapper added what the tool does not pass to `lle_engine_run`: `--boot-log`, `--volume 127`, `--fx-routing firmware`, `--library <Velvet Grand .npno>` for the piano and `--sample <nsmp4>` for the pad. SHARC tier `uop`. Shape error in dB, lower is better.

| Segment | Fast shape / tilt / level | LLE shape / tilt / level |
|---|---|---|
| lead_note | 6.97 / +4.0 / -5.9 | **6.31** / -2.0 / -18.2 (9 bands) |
| piano_chord | 3.40 / -0.4 / -7.4 | silent (`gap_test_silent`) |
| pad_chord | 5.48 / +1.5 / -0.4 | silent |
| farfisa_chord | 5.47 / +2.2 / +0.1 | silent |

- One of four LLE rows is scored, the first one recorded. The LLE lead is 18 dB quieter than the clip; the level comparison is context only ([hardware-comparison](hardware-comparison.md) s3).
- The other three renders are all-zero at the host. The piano library bound (load status 0). On the pad run the firmware-routing table reports a peak word of 3.4e38 delivered to the `pno2` block, which looks like a bad value on that path. No cause was established.
- The fast scores differ from the ones in [hardware-comparison](hardware-comparison.md) (piano 2.10, lead 9.83, pad 5.05, Farfisa 4.67). This run does not attribute the change.

## Not done

- **DAW smoke tests:** Reaper and Bitwig are not installed. Ableton Live 11 is, but driving it needs a desktop-control approval from the owner, so nothing was run.

## Implications

- ns4-fcg1 and ns4-shrk can narrow the root-cause search to LP12 / LP24, starting with `mega_line`.
- ns4-lle9 and ns4-tqci still need a quiet host.
- The audio clock crystal has to be measured, or photographed close up.

## Follow-ups

- Find why the piano, Farfisa and pad programs render silence in the LLE (ns4-axzd).
- Give `hw_compare.py` a per-segment way to pass the boot, library and sample flags (code with tests).

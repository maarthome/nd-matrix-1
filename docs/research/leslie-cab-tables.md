# Leslie cabinet tables in the ARM image, and the firmware Leslie against the LLE with them

- **Checked:** 2026-12-24
- **Sources (local, never committed):** OS v1.66 and v1.68 update files (`tools/nord_os_urls.py`), `target/fw_unpacked/bank0_CODE.bin`, boot log (`tools/arm_bulk_tables.py capture`, `target/bulk/pno_core1.script`), the factory bank `.ns4b` v1.66, `lle_census_native --organ-only`, `lle_engine_run` with the options of `tools/lle_full_census.py` (dry, `NS4_LLE_FIR_ACCEL=1`, stereo organ lane of D1404), `tools/lle_census_audio.py`. Numbers only: [data/leslie-cab-census.csv](data/leslie-cab-census.csv).
- **Question:** can the 370 tap cabinet tail (D306) be read from the user's OS update file, and what does the native firmware Leslie then still miss against the LLE (level, ring, rotor phase, speed switch)?

Tags follow `.agents/rules/provenance-in-code.md`.

## 1. The tables

| Item | Result | Tag |
|---|---|---|
| Format | `n` words, newest tap first (lag 0), each a signed 24-bit fraction (`word * 2^-23`, the ARM conversion at `0xC0204C34..58`); lags `n..402` are 0 | VERIFIED |
| Left cabinet (`DM 0x967FE..`) | `n = 363`, `0xC053BFA4`, sender call `0xC02053AC` | VERIFIED |
| Right cabinet (`DM 0x96634..`) | `n = 398`, `0xC053CC3C`, sender call `0xC020533C` | VERIFIED |
| Against the boot log | 0 of 402 lags differ, both cabinets (`tools/arm_leslie_cab.py`) | VERIFIED (run) |
| OS v1.68 | the same bytes `0x3A0` later (`0xC053C344`, `0xC053CFDC`) | VERIFIED (bytes found once each) |

So `NS4_LESLIE_TAIL` can name the OS update file itself (`fx/fw_leslie_cab.rs`, D128: read at run time, a FNV-1a check value per table). The `tools/fx_leslie_tail.py` file still works. Over the 76 organ census renders the two sources give byte identical output.

## 2. Native against the LLE, 18 factory programs with the rotary on

Method of [organ-dry-gap-by-model](organ-dry-gap-by-model.md) (note 60, organ only, effect slots off, third-octave colour gap, dB). All firmware columns use `--b3-processor on --b3-scanner on`. "Insertion gain gap" is (rotary on minus rotary off) native minus the same for the LLE, so no absolute scale enters.

| Median of 18 | engine rotary (`b3`) | `--leslie firmware`, no tail | with tail |
|---|---|---|---|
| Colour gap | 4.5 | 4.3 | **2.6** |
| Absolute insertion gain gap | 2.1 | 5.5 | **0.4** |
| Absolute width gap | 2.9 | 2.3 | **0.7** |

Rotary off on both sides: colour median 0.9 dB.

| Finding | Tag |
|---|---|
| The tail is the level and width gap of the firmware Leslie. [organ-dry-gap-by-model](organ-dry-gap-by-model.md) measured `--leslie firmware` without it | EMPIRICAL (run) |
| Ring: `advance` with the tail is the form that matches the LLE accelerator. `--leslie-ring firmware` with the tail is 18.7 dB median colour | EMPIRICAL (run) |
| `B3 Dual Samba` (17.8 dB) is the organ octave limit: 4.7 dB with `--organ-octave-limit` | EMPIRICAL (run) |
| Speed: the LLE holds the slow words `0x22B00` / `0x26000` and an advancing phase `DM(0xB2F23)` on a Slow program, zero words on `B3 70s Rock` (Stop). Both match the native words | VERIFIED (run, `--probe`) |
| Rotor phase is not aligned between the two runs and was not measured apart. It does not stop 8 of the 18 programs from reaching 1.4 dB or less | EMPIRICAL, open |

## 3. What is left: the drive stage and its input level

Apart from `Dual Samba` (section 2), the four worst programs are the four with the highest drive (3.7 to 6.0): `Shade`, `Solo n Walk B3`, `70s Rock`, `Ready ta Scream`, 8.6 to 10.6 dB.

| Test | Result | Tag |
|---|---|---|
| Drive words at recall | The LLE's ARM **does** write `v / 127` of the stored drive to `DM 0xB2F2D` and `0xB2F31` at the boot recall (`--dump-msgs`: `Shade` 47/127, `70s Rock` 76/127). `0xB2F2E` / `0xB2F32` get no write; writing 2 or 4 words natively renders the same colour and gain gaps | VERIFIED (run) |
| LLE drive forced to 0 (`--dsp-message`), native `boot` drive | 1.7, 3.8, 2.0, 0.3 dB (from 9.0, 9.0, 10.6, 8.6) | EMPIRICAL (run) |
| Native `--leslie-drive program` | 16.5, 19.3, 13.9, 21.1 dB: far more harmonics (`70s Rock` 2.5 kHz band -20 dB native, -50 dB LLE) although the port is word exact with drive on (golden `DRIVE`) | EMPIRICAL (run) |
| Cabinet input peak, both at drive 0 (`DM 0xE3200`, `0xE2E08`) | native 0.00046 to 0.00050 on every program; LLE 0.00016 to 0.00063; native over LLE 0.80 to 2.90, per program | EMPIRICAL (run) |

So the drive difference is the **level of the organ signal entering the processor**: the saturating stage depends on it, the linear path does not. The ratio is not one constant, so no input scale is added (it would be a fit). The organ bus level belongs to the organ code (`organ/`), not to the Leslie port. `--leslie-drive boot` stays the default of `--leslie firmware`.

This corrects the reading of [leslie-program-recall](leslie-program-recall.md) section 2 that a program recall leaves the drive words at their boot value.

## 4. The level entering the processor, `B3 Shade` (2026-12-26)

- **Checked:** 2026-12-26. **Sources (local, never committed):** factory bank v1.66, OS v1.66 update file, chip images built as in [a52-end-to-end](a52-end-to-end.md) section 2, `lle_engine_run --probe pno1:0xB2F1C:1`, `lle_census_native --organ-only --b3-processor on --b3-scanner on --leslie firmware` with a local print of the same word. Numbers only.
- **Question:** section 3 measured the cabinet input. What enters the processor itself, before the drive stage?

The routine keeps a peak follower of its mixed input, `max(|x0|, |x1|, previous * k)`, at `DM 0xB2F1C`; the port keeps the same word. Value at tick 9,000, note on at tick 1,500, velocity 100, effects off:

| Note | LLE | Native | LLE over native |
|---|---:|---:|---:|
| 36 | 0.1586 | 0.0559 | 9.1 dB |
| 48 | 0.1185 | 0.0479 | 7.9 dB |
| 55 | 0.1318 | 0.0502 | 8.4 dB |
| 60 | 0.1399 | 0.0540 | 8.3 dB |
| 72 | 0.1065 | 0.0398 | 8.6 dB |
| 84 | 0.1352 | 0.0416 | 10.2 dB |

| Finding | Status |
|---|---|
| Native is 7.9 to 10.2 dB under the LLE at the processor input on every note | EMPIRICAL (run, one program) |
| The second source the routine mixes in (the buffers behind `DM 0xB00E5`) is silent in the LLE, so the organ lane is the only input | EMPIRICAL (run, note 60) |
| Both layers are low: below the split one native unit sounds, above it the other | EMPIRICAL (run) |
| Native runs one processor per organ layer; the LLE runs one for the organ lane. With a saturating drive stage the two differ whenever both layers sound | structural, not measured |

The cause is the level of the organ signal the organ code hands to `process_leslie_firmware` (`organ/rotary.rs`), outside this package (`fx/`). No scale is added: one program does not give a law, and section 3 found the cabinet input ratio differs per program.

## Implications

- No default changes. `render_hash` is unaffected: `--leslie firmware` stays opt-in and the tail needs `NS4_LESLIE_TAIL`.
- `--leslie firmware` with `NS4_LESLIE_TAIL=<OS update file>` is within 0.4 dB median insertion gain of the LLE on the factory rotary programs.

## Follow-ups

1. Find the organ bus level law at the Leslie input (per program ratio in the CSV), then re-test `--leslie-drive program`.
2. Align the rotor phase.
3. In `organ/`: find the level law of the organ lane into the processor (section 4), and whether both layers should share one processor.

## Reproduce

```bash
python tools/arm_leslie_cab.py target/fw_unpacked/bank0_CODE.bin target/bulk/pno_core1.script
export NS4_WAVE_TABLES="<OS update file>" NS4_LESLIE_TAIL="<OS update file>"
cargo run --release -p nord-tools --bin lle_census_native -- "$BACKUP" "$WORK" --event 1500:on:60:100 --event 9500:off:60 --ticks 14000 --organ-only --b3-processor on --b3-scanner on --leslie firmware
```

LLE renders and score: the script of [organ-dry-gap-by-model](organ-dry-gap-by-model.md). The rotary-off rows clear `p.organ.rotary_enabled` in `mute_all_but_organ` for that build (a local edit). The cabinet input peaks come from `--probe pno1:0xE3200:810 --probe pno1:0xE2E08:810` against the same words of the native processor (a local print).

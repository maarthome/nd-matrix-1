# The ARM starts its own FX stage pump; the empty slot pools are what stop the install (`ns4-xic0`)

- **Checked:** 2026-12-24, `main` at `c550ca82`
- **Sources (local, never committed):** OS v1.66 (container at `0x79CB30`, fnv1a64 `5fd75f195e3671be`) unpacked with `ns4 inspect --unpack`; DSP images (`ns4_dsp_images.py`, `ns4_dsp_ldr.py`, `ns4_dsp_raw.py`); boot log (`arm_bulk_tables.py capture`); "B3 Old Forest" and "Vintage Vox J3" from the v1.66 factory bank, each stored with `make_program_eeprom.py`.
- **Question:** which ARM event starts the install pump `0xC021EEA0`, so the harness can send it?

Tags follow `.agents/rules/provenance-in-code.md`.

## 1. Answer

No event is missing. The pump is started by the ARM's own timer callback `0xC022D96C`, armed by the command setter `0xC021EB80` on an enable edit ([fx-enable-gating](fx-enable-gating.md) s1, VERIFIED listing). A `kRvbType` edit also starts it, without a call to that setter (VERIFIED, hit counts; the other path is not traced). It runs in `Arm0` with no host call. With empty stage pools it finds no free slot and writes nothing. With the pool counts served from the DSP images (`NS4_LLE_BOOT_POOLS=1`, D312) it writes the stages itself. There is nothing for the harness to send.

This replaces the reading of [lle-fx-stage-install](lle-fx-stage-install.md) s1 and rounds 3, 4 and 12, made before the pool counts were served.

## 2. Pump entries and stage writes without any host pump call (VERIFIED, one image)

Cumulative counts, "B3 Old Forest". Steps in order: 1,500 idle ticks, a key, MIDI program change to 1, then `apply` of the unit edits `kRvbType` 3, `kRvbEnable` 0 and 1, `kAmpEnable` 0 and 1, 1,500 ticks each. "Writes" is the sum of the entries of `0xC021D928`, `0xC021DA80`, `0xC021DC14`.

| After | Pump entries, empty pools | Writes | Pump entries, served pools | Writes |
|---|---:|---:|---:|---:|
| boot recall | 56 | 0 | 56 | 10 |
| key | 56 | 0 | 56 | 10 |
| program change | 82 | 0 | 101 | 26 |
| `kRvbType` 3 | 110 | 0 | 129 | 26 |
| `kRvbEnable` 0, 1 | 166 | 0 | 185 | 38 |
| `kAmpEnable` 0, 1 | 222 | 0 | 301 | 110 |

A program change and an edit start the pump; a key does not. "Vintage Vox J3" behaves the same (boot 9 writes, last step 107). With served pools the stage windows receive posts on comm 0 (FX) and comm 1 (PNO).

The test `crates/nord-lle/tests/fx_pump_self_start.rs` asserts the pump and writer behaviour (program change and reverb enable).

## 3. The silent Vox host is a routing gap, not a missing stage (EMPIRICAL, one run each)

`lle_golden --scenario pno-key --ticks 12000`, host peak in dBFS. "Route" is `NS4_LLE_CORE_ALIAS=pno1:pno2 NS4_LLE_STRIP_TX=pno2:c0000:fx1:2 NS4_LLE_FIR_ACCEL=1`; "install" is `NS4_LLE_FX_INSTALL=1000,25`.

| Stages | Old Forest | Old Forest, route | Vox J3 | Vox J3, route |
|---|---:|---:|---:|---:|
| none | -36.4 | -29.3 | silent | -38.8 |
| `NS4_LLE_BOOT_POOLS=1` | -30.6 | -23.8 | silent | -33.3 |
| install | -30.6 | -23.8 | silent | -33.0 |

Vox is silent without the route whatever installs the stages; its lane (`pno1`) is driven in every run. The reason is in [lle-fx-stage-install](lle-fx-stage-install.md) rounds 37 and 38: Vox has a per-program reverb, so the FX core 1 gates that pass the harness's lane are closed. The route is the firmware's wiring ([lle-fx-routing](lle-fx-routing.md)) and stays opt-in.

## 4. Reproduce

Image directory as in [golden-audio](golden-audio.md) s2, plus `boot_log.jsonl` and `arm/eeprom.bin` = `arm/eeprom-organ.bin` = the program.

```bash
NS4_LLE_DIR=$PWD/.reference/img cargo test --release -p nord-lle --test fx_pump_self_start -- --nocapture
```

```bash
NS4_LLE_BOOT_POOLS=1 cargo run --release -p nord-tools --bin lle_golden -- --dir .reference/img --scenario pno-key --ticks 12000 --write --pins target/pins.txt
```

## Implications

- `NS4_LLE_FX_INSTALL` and the host pump schedule of `--fx-reverb` stand in for something the ARM does itself once the pools are served. Removing the host calls changes output and was not measured.
- A silent organ host without the route cannot be fixed by the stage install alone.
- No default changes.

## Follow-ups

1. Check per slot that a recall installs what the program enables (OQ68).
2. Re-run the census with served pools and the route; not done here.
3. Decide whether `NS4_LLE_BOOT_POOLS` and the firmware route become default (changes sound, owner's call).

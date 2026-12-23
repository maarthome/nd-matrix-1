# Reverb dry and wet level: the port against the LLE, every type and several amounts

- **Checked:** 2026-12-23.
- **Sources (local, never committed):** OS v1.66 images, `boot_log.jsonl` (`tools/arm_bulk_tables.py capture`), factory program "B3 Old Forest" as `arm/eeprom-organ.bin`, `lle_golden --scenario pno-key`, `reverb_lle_ab`. Data: [data/fx-reverb-wet-amounts.csv](data/fx-reverb-wet-amounts.csv).
- **Question:** bean `ns4-ubmo`. Does the native wet level match the LLE, per `kRvbType` and amount, and does the firmware show a dry / wet law the port lacks?

## 1. Short answer

It matches. Over 31 renders the held wet level of the port is within 0.5 dB of the LLE on every type, including Spring (types 0 and 1, not compared before). The law is `out = reverb_dry(v) x bus + reverb_send(v) x wet`, which the port already runs (`fx/fw_map.rs`). **Nothing is ported.**

## 2. Levels

Held wet level, dB, the second before the release of one held note (2-frame piano bus routine in the LLE, the port's 4-frame routine).

| Type | amount 38: LLE / port | amount 127: LLE / port | sample residual, dB |
|---|---|---|---:|
| 0 Spring | -59.7 / -59.7 | -43.2 / -43.2 | -60.8 |
| 1 Spring 2 | -57.6 / -57.6 | -41.1 / -41.1 | -59.3 |
| 2 Booth | -44.7 / -44.7 | -28.2 / -28.2 | -19.9 |
| 3 Booth var | -44.7 / -44.7 | -28.2 / -28.2 | -19.5 |
| 4 Room | -47.1 / -47.1 | -30.6 / -30.6 | -18.1 |
| 5 Room var | -46.8 / -46.8 | -30.3 / -30.3 | -20.8 |
| 6 Stage | -55.9 / -55.4 | -39.4 / -38.9 | -13.8 |
| 7 Stage chorale | -52.1 / -52.6 | -35.7 / -36.1 | 0.4 |
| 8 Hall | -54.6 / -54.7 | -38.1 / -38.2 | -18.9 |
| 9 Hall chorale | -56.1 / -56.5 | -39.6 / -40.0 | -0.7 |
| 10 Cathedral | -54.6 / -54.7 | -38.2 / -38.2 | -17.0 |
| 11 Cathedral chorale | -56.4 / -56.1 | -39.9 / -39.6 | 0.6 |

Other amounts: type 0 at 64: -51.7 / -51.7, type 0 at 96: -46.3 / -46.3, type 4 at 64: -39.1 / -39.1, type 4 at 96: -33.7 / -33.7, type 8 at 64: -46.7 / -46.7, type 8 at 96: -41.2 / -41.3.

- The send is linear: with the harness's dry path taken out, a render at 38 equals `dry(38) x bus + send(38) x wet(127)` to -122, -117 and -119 dB for types 0, 4 and 10. So amounts not listed follow the `kRvbAmt` words. VERIFIED (run).
- Spring types agree sample by sample (-59 to -61 dB). The multi-tap types differ more sample by sample (the LLE piano bus runs the 2-frame routine `0x1211C1`, the port is the 4-frame `0x120FDB`; the chorale types also start their modulation elsewhere). ASSUMED cause.
- T60 after the release agrees to 0.4 s or better except Hall chorale (8.1 against 7.2 s), Cathedral (15.1 / 14.0) and Cathedral chorale (17.9 / 14.7). The straight-line fit covers only about 1.6 s of tail, so long values are rough.

## 3. Method

```bash
export NS4_LLE_FIR_ACCEL=1 NS4_LLE_CORE_ALIAS=pno1:pno2 NS4_LLE_STRIP_TX=pno2:c0000:fx1:2 NS4_LLE_BOOT_POOLS=1 NS4_LLE_FX_INSTALL=2600,50 NS4_LLE_FX_EDIT_UNITS=fx1
NS4_LLE_FX_EDIT="1BA=<type>,1BC=<amount x 65536>" lle_golden --dir <lle dir> --scenario pno-key --ticks 112000 --wav <out> --write --pins <pins>
```

`<lle dir>` needs `boot_log.jsonl`; without it the B3 programs are silent on every chip, with no error. From the renders at type 8 and amounts 0, 38 and 127, the harness's direct dry path is `D = (a38 - 0.98867 a0 - 0.150105 a127) / (1 - 0.98867 - 0.150105)` ([reverb-lle-double](reverb-lle-double.md)). `bus = a0 - D`, `wet = aX - D`, then:

```bash
cargo run --release -p nord-tools --bin reverb_lle_ab -- --dry <bus.wav> --wet <wet.wav> --type <type> --amount <amount> --release-s 2.9 --ring-words
```

## 4. What this does not cover

- The hardware. A wet level against a recording is still not measured.
- The synth buses' 4-frame routine in the LLE, and the Dark and Bright colours.
- Reverb GLOBAL ([reverb-global-cell](reverb-global-cell.md)).

## Implications

- The wet level and dry / wet items of `ns4-ubmo` are closed against the firmware in the simulator. Its hardware criterion stays open.

## Follow-ups

- One hardware note with a clean release on a known program.

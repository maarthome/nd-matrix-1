# Which map record a sample note plays: velocity takes no part

- **Checked:** 2026-12-26, OS v1.66.
- **Sources (local, never committed):** factory bank; chip images built as in [native-vs-lle-full-sound](native-vs-lle-full-sound.md) section 6; `sample_pitch_native`; `tools/sample_zone_velocity_check.py` (the real ARM sample loader and voice update, SHARC LLE).
- **Question:** how does the firmware choose between `\0map` records, and do their velocity ranges count (audit G01, bean `ns4-5m4r`)?

## Method

One factory program with a SAMPLE layer and one of its samples. Map records of the sample are rewritten (checksum renewed), the sample is bound in the LLE, key 60 is struck, and the zone pitch word the ARM sends to the SY is read. Each record has its own word here, so the word names the record.

```bash
target/release/sample_pitch_native BK.ns4b target/sp --limit 6 --keys 60
```

```bash
uv run python tools/sample_zone_velocity_check.py target/sp/cases.jsonl target/lledir --case 0
```

Run on cases 0, 4 and 7 (three samples: 56, 44 and 40 records). `Z` is the record of key 60; `lower` follows it in the file and `upper` precedes it.

## Result

| Variant | Velocities | Record played | Status |
|---|---|---|---|
| unchanged | 20, 110 | `Z` | VERIFIED (run) |
| `lower` also covers 60, soft 1..63 and `Z` 64..127, or the reverse | 20, 110 | `lower`, all four | VERIFIED (run) |
| `upper` also covers 60, same splits | 20, 110 | `Z`, all four | VERIFIED (run) |
| the `Z` and `lower` pair in the other file order | 20, 110 | `Z` | VERIFIED (run) |
| `Z` alone on 60 with range 100..127 | 20, 64 | `Z` | VERIFIED (run) |

The three samples agree. Velocity never changed the record. Of two records on one key, the one later in the file wins.

## Not determined

| Item | State |
|---|---|
| A key no record covers | not run; the engine keeps its nearest root (ASSUMED) |
| Velocity ranges of `.npno` pianos | not this path |
| A level or filter effect of the ranges | only the zone word was read |
| Hardware | none available |

## Implications

- No factory sample has velocity layers or two records on a key ([sample-pitch-census](sample-pitch-census.md)), so factory programs cannot show the difference.
- The engine's velocity layer choice was ASSUMED and contradicted the firmware. Default since [D1706a](../decisions/D1706a-sample-zones-ignore-velocity.md); `--legacy-sample-zone-select` restores it.

## Follow-ups

- None for the factory bank.

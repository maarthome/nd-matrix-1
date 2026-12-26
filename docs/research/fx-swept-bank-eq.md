# What the six rows of the bank `0x2f730c` are: a per-voice peaking EQ (bean ns4-98f3, OQ21)

- **Checked:** 2026-12-26, OS v1.66.
- **Sources (local, never committed):** `bank0_CODE.bin`, the PNO core 2 loader image inside it, the listing of `sharc-disasm`, the SHARC interpreter `sharc-run`, `tools/sample_eq_lle.py`. Builds on [fx-swept-bank-law](fx-swept-bank-law.md) and [sample-style-chunk](sample-style-chunk.md).
- **Question:** which DSP stage reads DM `0xB1CCE`, and what do the rows `A, B, A', B', C, C'` mean?

## 1. Result

The six rows are the coefficients of **one peaking EQ band per voice** on PNO core 2. It is a Chamberlin state variable filter whose band output is added to the dry signal. It is not the Amp EQ and not LP24 / HP24.

| Row | Name | Used when | Role |
|---:|---|---|---|
| 0 | `A` | cut (`g < 1`) | band gain `K` |
| 1 | `B` | boost (`g >= 1`) | band gain `K` |
| 2 | `A'` | cut | damping `q` (sent negated) |
| 3 | `B'` | boost | damping `q` (sent negated) |
| 4 | `C` | cut | frequency coefficient `f` |
| 5 | `C'` | boost | frequency coefficient `f` |

```
low  += f * band
high  = x - low - q * band
band += f * high
y     = x + (g - 1) * K * band
```

- `g` is the linear gain. The note-on blends the two gain words of the key by the velocity weight, on the raw float bits (`g0 + (g1 - g0) w` on the 32-bit patterns, [sample-style-chunk](sample-style-chunk.md)). The low half of the word is the zero velocity value, the high half the full velocity value.
- `K` is about `q` in every row set, so the peak gain is about `g`.
- One pass runs two frames.
- The dry gain (`x` above, taken as 1) is a voice word copied from `DM(9, I4)` at note-on. Its source was not traced.

## 2. Evidence

| Claim | Check | Result | Tag |
|---|---|---|---|
| Note-on selects `K`, `q`, `f` by the sign of `g - 1` | `python tools/sample_eq_lle.py verify bank0_CODE.bin --sharc-run target/release/sharc-run --cases 1500` runs `0x120522` of the firmware image for random keys, gain pairs and velocities | seeds 1 and 7: 0 of 21,000 words over `5e-6` relative, largest `3.7e-6` | VERIFIED (interpreter) |
| The audio loop is the recurrence above | same command: one pass at `0x124EA8` with random input and state, both outputs and both states | same | VERIFIED (interpreter) |
| The comparison is not exact | the interpreter keeps 40-bit registers and stores 32, the model rounds after every operation | cause ASSUMED, bound measured | |
| Peak sits on the ARM frequency axis | `sample_eq_lle.py response`: peak of the recurrence at 43,402.34 Hz against `65 (8000/65)^(i/127)` | within 2.9 % over indices 0, 32, 64, 96, 127, all three sets, +-12 dB | EMPIRICAL |
| Peak gain is the blend gain | same | +-12 dB asked, 11.89 to 12.41 dB of magnitude | EMPIRICAL |

## 3. The three row sets are three widths

`[obj + 0x1C8]` picks the set ([fx-swept-bank-law](fx-swept-bank-law.md)). Damping at index 64:

| Selector | Row set | `q` boost | `q` cut | Boost `Q = 1/q` |
|---:|---:|---:|---:|---:|
| 0 | 1 | 0.68 | 3.27 | 1.5 |
| 1 | 0 | 0.34 | 1.80 | 2.9 |
| 2 | 2 | 0.17 | 0.97 | 5.8 |

Reading the selector as wide / medium / narrow is EMPIRICAL (from the numbers). No panel label was read.

## 4. Which sound it belongs to

The ARM sender `0xC01BE108` is one of the `\0sty` sample senders, and PNO core 2 loads the tables once at note-on only when a sample's tables are filled ([sample-style-chunk](sample-style-chunk.md)). By `tools/sty_send_map.py`, bytes 43, 55, 67 and 89 change the float words and bytes 47 to 75 the gain words. So the reading is: bytes 43, 55, 67 the frequency at keys 40, 64, 88; bytes 47, 59, 71 the gain at zero velocity; 51, 63, 75 at full velocity; byte 89 the width. The byte to object field join was not run (EMPIRICAL).

The note-on turns the band on by bit 3 of a voice flag word (`DM(8, I4)`). What sets that bit is not traced.

## Implications

- The engine's sample playback does not model this band. A port goes into the sample voice, not into `fx/`.
- The "LP24 / HP24 sections" reading of the row groups is rejected.

## Follow-ups

1. Trace the flag word (bit 3) and the dry gain `DM(9, I4)`.
2. Join bytes to object fields by running the `\0sty` parser.
3. Port the band into the sample voice, with the factory `\0sty` values as the test set.
4. The same ORG cores 1 and 2 receive the tables; no load was seen there ([sample-style-chunk](sample-style-chunk.md)).

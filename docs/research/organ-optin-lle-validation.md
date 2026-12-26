# Organ and piano level opt-ins against the LLE, program by program

- **Checked:** 2026-12-24
- **Sources (local, never committed):** OS v1.66 (`NS4_WAVE_TABLES`), factory bank `Nord Stage 4 Factory Restore RevK v1.66.ns4b`, LLE images `target/lle/img`, `main` after #1423 (stereo organ lane, D1404). Rows: `data/optin-lle-levels.json`.
- **Question:** which of the organ and piano level opt-ins are ready to become defaults, judged against the LLE; and where Farfisa and rows 3 and 25 of [audio-remaining](audio-remaining.md) stand after #1327.

## 1. Method

| Side | Organ (33 sounding of 38 programs with the organ on in scene I) | Piano (69 programs whose only sound is piano layer A) |
|---|---|---|
| Native | `lle_census_native --organ-only`, every effect off | `lle_census_native`, every effect off |
| LLE | `lle_engine_run --fx-routing firmware`, swell pedal 127, host x 2 | `lle_golden --scenario smp-key` bus tap, composed to the DAC (`lle_piano_organ_balance.py`) |
| Level | `lle_census_audio` held RMS | onset-aligned held RMS (`held_rms_db`) |

Note 60, velocity 100. Gaps below are native minus LLE in dB. EMPIRICAL throughout.

The `lle_engine_run --smp-bus-tap` level is not used for the piano: its SMP port is assumed, and on `Felt Upright`, `Velvet Grand` and `White Grand` it sat 2.4 to 4.4 dB from the composed tap, not by one constant. The composed tap reproduces the three published anchors (+0.49, +0.39, +0.37 dB with `--firmware-piano-fx1`).

## 2. Organ

Sets: `default`; `+pipe` = default with `--firmware-pipe-velocity`; `chain` = `--organ-level chain`; `ops` = chain with `--firmware-pipe-velocity --firmware-b3-chain-swell`; `proc` = `ops` with `--b3-processor on --b3-scanner on`. Median level gap:

| Engine | n | default | +pipe | chain | ops | proc |
|---|---|---|---|---|---|---|
| Vox | 7 | +6.85 | +6.85 | +0.04 | +0.04 | +0.04 |
| Pipe1 | 2 | +4.33 | +10.42 | -6.81 | -0.72 | -0.72 |
| Pipe2 | 2 | +4.49 | +10.59 | -6.64 | -0.56 | -0.56 |
| B3 | 20 | +3.50 | +3.50 | -7.62 | -3.71 | -1.39 |
| Farfisa | 2 | +7.42 | +7.42 | +7.42 | +7.42 | +7.42 |

- All 33: mean absolute gap 5.05 (default), 5.59 (chain), 3.15 (ops), 1.96 (proc); within 1 dB: 2, 9, 13, 17.
- B3 third-octave colour gap, median: 7.39 (default), 7.88 (ops), 4.58 (proc).
- B3 spread stays wide: -7.48 to +4.16 with `proc`. The three programs at +2 to +4 dB (`B3 70s Rock`, `Ready ta Scream`, `B3 Shade`) have a rotary drive of 3.7 or more (Leslie, not examined here). The causes of the negative tail are not established.
- `--firmware-pipe-velocity` alone moves Pipe 6 dB further from the LLE, and `--firmware-b3-chain-swell` does nothing outside `chain`.

### 2.1 Farfisa

| Native | Tiny Transistor level / colour | Farfisa II level / colour |
|---|---|---|
| default, and `chain` (the Farfisa bus ignores the level law) | +7.79 / 21.6 | +7.04 / 17.1 |
| `--farfisa-processor on --tone-source farfisa` | -10.31 / 6.4 | -9.31 / 5.4 |
| the same under `chain` | -12.51 / 6.4 | -11.51 / 5.4 |

Not closed. A bus gain cannot fit it: the lane level depends on 21 register words ([organ-farfisa-register-words](organ-farfisa-register-words.md)) and the ARM code that writes them is not located.

## 3. Piano

| 69 programs | default | `--firmware-piano-fx1` |
|---|---|---|
| Median gap | +7.92 | +0.79 |
| Mean absolute gap | 7.55 | 2.25 |
| Within 1 dB | 2 | 26 |
| Largest absolute gap | 17.79 | 11.44 |

The switch is further from the LLE on 7 of 69. The rest of the spread follows the sound and its settings ([piano-layer-b-bus](piano-layer-b-bus.md)); the worst are `Unstable CP` +11.4 and `Snappy D6` -9.5.

## 4. Verdicts for a default flip

| Switch | Verdict | Reason |
|---|---|---|
| `--firmware-piano-fx1` | Ready on level | Words VERIFIED (D1367). Its placement after the layer FX is ASSUMED equivalent for linear stages. The owner preferred the default piano chain by ear on 2026-11-15 ([D1314b](../decisions/D1314b-the-remaining-verified-ports-are-the-default.md)). 155 of 384 programs sound a piano layer in scene I |
| `--firmware-pipe-velocity`, `--firmware-b3-chain-swell` | Ready only together with `--organ-level chain` as default | Alone they are worse or inert. `chain` removes `K` (D334, the owner's call). 7 programs with a Pipe section, 24 B3 ones (D1394) |
| `--b3-processor` with `--b3-scanner` | Not ready | Closer (mean gap and colour), but ASSUMED mute, clock and ring-down and over the CPU budget (D1314b); this run changes neither |
| `--firmware-velocity-curves` | Not ready | This route does not drive Aux KB or Extern, so there is no LLE check; piano velocity stays approximate by up to 15 steps (D1307) |
| `--chorus-ext40` | Not ready | SHARC oracle null is good (D365); CPU does not fit (D1314a). Not re-measured here |

Organ and piano should flip together. Piano alone leaves the organ default about 3 to 7 dB over the piano relative to the LLE; organ alone leaves the piano about 8 dB over the organ.

## 5. Reproduce

```bash
export NS4_WAVE_TABLES="<OS v1.66 update .exe>"
cargo build --release -p nord-core --bin ns4 -p nord-tools --bins
B=".reference/Nord Stage 4 Factory Restore RevK v1.66.ns4b"
# entry files: one `Program/<bank>/<name>.ns4p` per line (ns4 inspect: organ on in scene I; piano only)
uv run python tools/lle_optin_levels.py organ --bin target/release --lle-dir target/lle/img \
  --backup "$B" --entries organ.txt --work target/lle/optin-organ --json organ.json
uv run --with unicorn --with numpy python tools/lle_optin_levels.py piano --bin target/release \
  --lle-dir target/lle/img --images target/lle/img --unpacked target/fw_unpacked \
  --eeprom target/oled/eeprom.bin --backup "$B" --entries piano.txt --work target/lle/optin-piano --json piano.json
```

`--lle-dir` needs `arm/eeprom.bin`. The Farfisa rows of s2.1 are `lle_census_native ... --organ-only` with the flags shown, compared with the same LLE WAVs.

## Implications

- Vox and Pipe levels match the LLE under `chain` with the Pipe operand. B3 is within 1.4 dB on the median with the processor, with a wide spread.
- Row 25: the LLE against the native render was re-measured on the stereo lane. The LLE against the hardware clips was not re-run.

## Follow-ups

1. Find the ARM writer of the Farfisa tab words, then port them opt-in.
2. B3: rank the remaining gap by drawbar register and rotary drive.

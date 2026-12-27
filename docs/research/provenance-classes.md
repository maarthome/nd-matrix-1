# Every ASSUMED and EMPIRICAL tag, sorted by what could prove it

- **Checked:** 2026-12-27, `main` at `7504bcb3`.
- **Sources:** every comment block under `crates/` that carries `ASSUMED` or `EMPIRICAL`, grouped by the parser of `tools/check_verified.py`. Data: [provenance-classes.csv](data/provenance-classes.csv).
- **Question:** which of these tags can be proven with the firmware or the LLE, which need the real keyboard, and which are our own choice?

## Counts

| Crate | Firmware or LLE | Needs keyboard | Our design | Blocks |
|---|---:|---:|---:|---:|
| `nord-core` | 730 | 41 | 157 | 928 |
| `nord-sharc` | 92 | 116 | 125 | 333 |
| `nord-arm` | 49 | 38 | 72 | 159 |
| `nord-tools` | 33 | 3 | 92 | 128 |
| `nord-lle` | 73 | 15 | 28 | 116 |
| `nord-gui` | 49 | 0 | 35 | 84 |
| `nord-plugin` | 22 | 0 | 27 | 49 |
| `nord-panel` | 7 | 26 | 0 | 33 |
| `nord-manager` | 2 | 1 | 0 | 3 |
| **Total** | **1057** | **240** | **536** | **1833** |

Estimated audible effect of the firmware or LLE rows:

| Score | Meaning | In the default render | Not in it |
|---:|---|---:|---:|
| 3 | many programs | 26 | 11 |
| 2 | few programs or subtle | 142 | 42 |
| 1 | opt-in paths or rare | 110 | 428 |
| 0 | none | 134 | 164 |

## How it was sorted, and what that is worth

- The classes are a reading of each comment block, with the source opened only where the block was not enough. Nothing was run. **`firmware_or_lle` means "judged provable", not "the proof was located".**
- A block with mixed claims takes the strongest class: firmware over keyboard over design. So the keyboard count is a floor.
- The audible score and the default column are estimates from the text and the default switch set. They were not measured.
- One block can hold several claims, so the counts are blocks, not constants.
- Some blocks still say "opt-in" for paths that are on by default now, so a tag's wording can be stale.
- Line numbers are those of the commit above.

## Implications

- The `firmware_or_lle` rows with score 3 or 2 in the default render are the work list, in the order of the CSV.

## Follow-ups

- Settle rows from the top. A row changes tag only with a test that fails when the value changes and compares it with firmware or LLE output.

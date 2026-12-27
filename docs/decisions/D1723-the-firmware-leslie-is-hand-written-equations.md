### D1723. The firmware Leslie is hand written equations; the generated ports are removed

- **Status:** proposed 2026-12-26; accepted when the PR is merged. Supersedes [D302](D302-the-firmware-leslie-runs-as-a-typed-port-generated-from-the.md) and closes its D128 exception.
- **Decided by:** the plan of bean `ns4-swb2` (D302 exception: tracked until hand written equations replace the files); the coordinating session reviews.
- **Context:** The whole Leslie routine runs as equations (`fw_leslie_eq_*.rs`, PR 1682 and PR 1717). The generated tagged and typed ports were kept only as test oracles and as a cabinet fallback for pointer shapes the processor never sets.
- **Decision:** Delete `fw_leslie_main_*.rs`, `fw_leslie_callee.rs`, `fw_leslie_typed_callee.rs` and `tools/fx_leslie_typed_gen.py`. Tests hold fingerprints of the whole machine after every call, recorded from those ports before deletion. The oracle goldens stay.
- **Why:** D128 lets firmware derived code only shrink, and the fingerprints catch the same differences the side by side comparisons caught, for the same inputs.
- **Alternatives:** Keep the tagged port as a test oracle (keeps about 1,900 generated steps tracked for no run time use); keep only the oracle goldens (checks outputs, not the machine state).
- **Impact:** A new input scenario can no longer be compared against a step port in the tree; check it against the oracle (`tools/fx_leslie_check.py`) or check out the parent commit. `tools/fx_leslie_rust_gen.py` is only the step translator of the reverb generator.

### D1708. Test-only synth captures are replaced by digests

- **Status:** accepted
- **Decided by:** bean `ns4-u8o2` session, under D128
- **Context:** `synth-knob-laws.csv` and `synth-velocity-law.csv` held captured ARM and DSP words. No runtime code read them; tests compared the ported laws with them.
- **Decision:** Remove both files. A law that reproduces its captured words bit for bit is pinned by the FNV-1a 64 of those words (knob, vibrato rate and layer pan laws). The velocity law is within 1 ulp of its series, so its test pins the model words and `tools/synth_velocity_law.py oracle` repeats the comparison from the local image.
- **Why:** The tests keep their strength for the bit exact laws, and the repository holds no captured words. No render changes.
- **Alternatives:** Keep the captures (they are class C). Read them from a local file and skip in CI (CI would stop checking the laws). Store the velocity residuals (the captured words in another encoding).
- **Impact:** The other rows of the knob capture (ids without a law in code) are no longer in the tree; `tools/arm_edit_knobs.py` rebuilds them. The CI check of the velocity law against the oracle series becomes a local one. Git history keeps both files.

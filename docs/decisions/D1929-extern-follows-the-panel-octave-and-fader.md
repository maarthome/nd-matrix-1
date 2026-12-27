### D1929. An Extern layer follows its panel octave shift and fader

- **Status:** accepted
- **Decided by:** research task (bean ns4-xtrn).
- **Context:** An Extern layer transposed by `ExternLayer::octave_shift`, which no control, host parameter or program wrote. The fader's CC7 was polled only by `process_block`, which neither the standalone nor the plugin calls. The manual (p.46-47) gives Extern layers both controls. No firmware or LLE run covers them.
- **Decision:** Notes are shifted by the layer's OCTAVE SHIFT (`SynthLayer::octave_offset`) and `octave_shift` is removed. Every render pass polls the fader. A program load sends CC7 only for a layer with Send On Load on.
- **Why:** Both are panel controls that did nothing. With the shift at 0, the fader still and no program load, the output is what it was, and audio is not touched. No opt-out: the old behaviour has no use.
- **Alternatives:** A separate Extern octave control (a second value for one button); put both behind an opt-in (the controls would stay dead by default); send CC7 on every load (Send On Load Off would then send).
- **Impact:** A saved setup with an Extern layer and a non zero Synth octave now sends shifted notes. `ExternLayer` loses a public field.

# Synth Shape saw and Shape triangle words

Checked: 2026-12-23 (OS v1.66).

Sources: ORG core 2 stages `0x12169D` and `0x1212D3` in the SHARC oracle (`tools/synth_wave_oracle.py`), model `tools/synth_wave_model.py`.

Question: what do SHAPE wave 1 (saw) and wave 0 (triangle) play, and which word does Osc Ctrl give them?

## 1. Shape saw (VERIFIED)

```bash
python3 tools/synth_wave_oracle.py --image target/dsp/dsp_image_2_ORG.d/core2_sram.bin --stage 0x12169D
```

320 of 320 output words equal at random `s5`. Each oscillator is two half-amplitude calls of the saw helper `0x12501F`, the second offset by `2 FIX(-s5 2^30)` phase words:

```text
a    = 2 i_sy                          i_sy: increment in cycles per SY frame
g    = C (B + clip(A - a, +-B))        the saw helper fade
out  = g / 2 (saw(p) + saw(p - s5 / 2))
s5   = Osc Ctrl knob / 127, plus modulation
```

At knob 0 it is the plain saw. At 127 it is the saw an octave up. The engine played a plain saw at every knob position.

## 2. Shape triangle (VERIFIED, no change)

`--stage 0x1212D3`: 320 of 320 words equal. Its shape word is `clip(s17 + s19, 1)` with `s17 = knob / 127` ([synth-osc-ctrl-law](synth-osc-ctrl-law.md) has the control words). The default table's SHAPE row multiplies the knob by 1.0, so the engine already gives the stage the firmware word. The row's gain and cutoff factor stay empirical.

## 3. Implications

- `--synth-fw-shape` plays stage `0x12169D` for SHAPE wave 1 ([D1291](../decisions/D1291-synth-shape-saw-stage-opt-in.md)).
- The census item "Shape triangle uses a fitted shape word" needs no engine change.

## 4. Follow-ups

- A hardware recording of a Shape saw sweep would confirm the level against the plain saw.

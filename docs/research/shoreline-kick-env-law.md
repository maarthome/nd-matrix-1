# A:18 Shoreline Whl missing kick: the filter envelope sweep

- **Checked:** 2026-12-23
- **Sources (local, never committed):** `Nord Stage 4 Factory Restore RevK v1.66.ns4b` (`Program/Bank A/Shoreline Whl.ns4p`, `Boxxx.ns4p`); OS v1.66 ARM and ORG core 2 images; committed transcription [data/piano_events_z0UQuhlwkWI.json](data/piano_events_z0UQuhlwkWI.json). The hardware video `z0UQuhlwkWI` (A:18 from 202 s to 226 s) could **not** be fetched (YouTube bot check), so no number here is measured against hardware audio.
- **Question:** the owner reports that A:18 lacks the kick the hardware plays (the link points at 192 s, inside A:17; A:18 starts at 202 s).

## 1. Cause

| Fact | Value | Tag |
|---|---|---|
| Kick source | Synth layer A: noise stage into Ladder24, cutoff knob 0, resonance 1.0, filter envelope amount 0.59, arpeggiator UP at a Master Clock half note (1.11 s at 108 BPM) | VERIFIED (program decode, `arp_trace`) |
| Default envelope sweep | `2^(amount * 8 * level)`: 96 semitones at full amount | code |
| Firmware envelope sweep | 127 semitones at full amount (D200, D236) | VERIFIED (oracle, `fw_cutoff_env.rs`) |
| Solo layer A peak, default / firmware sweep | -41.5 / -21.3 dBFS | EMPIRICAL (engine render, key 36, velocity 90) |
| First step, default / firmware sweep, rms of 40 ms | -48.6 / -28.9 dBFS; the firmware one falls from about 105 Hz to 19 Hz | EMPIRICAL |
| Full mix, keys 48 60 64 67 held | RMS 0.0637 to 0.0659; 40 to 200 Hz at the arp steps up by 0.8 to 8.6 dB | EMPIRICAL |
| A:28 Boxxx solo layer A with the firmware sweep | peak -14.2 to -12.9 dBFS, same 37 Hz low peak | EMPIRICAL |

384 factory programs (`program_sweep <backup> --notes 60,64,67`, with and without the flag): 42 renders differ, 32 by more than 0.01 dB RMS, 2 by more than 1 dB (`Dramatic Opening` +3.05, `J3 Soul Lead` +1.27), no NaN or Inf, no newly clipping or newly silent render (EMPIRICAL).

The missing oscillator constant and ladder pole of the Boxxx kick (D363) are already default and apply here.

## 2. Why the firmware law is not the default

D223 and D327: the law on **every** filter type fails D22 (`synth_lead` 0.64 to 3.40, `synth_silkpad` 1.69 to 4.41, `synth_horizon` 1.43 to 3.19). None of the programs of those three clips has a Ladder24 layer (checked by decoding them). The clips with a Ladder24 layer and envelope amount above 0 are `synth_80s`, `synth_leaky` and `organ_pipe` (layer B); in [data/firmware_laws_guard.json](data/firmware_laws_guard.json) the full law moves them by -0.04, +0.04 and +0.01. That file predates D363, so these three numbers are stale, and D363 reports `sci_fi_80s` 1.66 and `leaky_stabs` 1.68 with the law on the newer default.

The clips disagree with a law that equals the oracle, so other parts of the default must compensate:

| Default divergence from the firmware | Evidence |
|---|---|
| 96 instead of 127 semitones of filter envelope | D200, D236 (VERIFIED) |
| Stale envelope rate tables, up to 2.56 times too fast | D237 (VERIFIED) |
| Cutoff factors per wave row and filter type (0.8 to 4.4) that the firmware does not have | D236, `p_type.rs` (EMPIRICAL) |
| Clip note lists are unreliable | owner remark in D363 |

Removing only the factors does not fix it (D236: `lead` and `pad` stay worse). The full cause for LP12 / LP24 is **not found**.

## 3. An oracle run that did not help

`tools/synth_e2e_oracle.py` on Smooth Lead, Silk Pad and Leaky Stabs II: the recall stream replayed into the oracle does not carry the program's filter words. Steady `R` (`DM 0xC2925`) is 277 Hz for both Smooth Lead (native 370 Hz) and Silk Pad (294 Hz), 9.6 kHz for Leaky (2500 Hz), and the resonance position (`DM 0xC2926`) is the neutral 64.00 in all three. The filter gain it prints (oracle +6.0 and +3.9 dB, native -0.4 and -1.3 dB) compares different filter settings and is **not** evidence. [synth-rows-unison](synth-rows-unison.md) used the same harness for its filter gap; whether that gap has the same confound was not checked.

## Implications

- `--synth-fw-env-law-ladder` restores the kick and leaves every non Ladder24 layer bit identical.
- Owner listening (2026-12-23, chat): the kick is there in the full mix render with the flag. No A/B against the hardware.
- It stays opt-in until the D22 clips can be rendered or the owner accepts a D22 exception (as in D363).

## Follow-ups

1. Run the D22 guard with the flag (needs the Part A clips).
2. Oracle filter output with the cutoff, resonance and envelope words injected as in `tools/synth_env_trace.py`, then compare native LP12 / LP24 with the fitted factors off and the settled tables on.
3. Check the filter words of the `synth-rows-unison` oracle runs.

# Output safety limiter

Status: v1.0

A deliberate deviation from the hardware, asked for by the owner: the firmware hard clips at the master stage ([master-stage-clamp](../research/master-stage-clamp.md)), the engine limits instead. On by default.

## What the user needs to know

| Topic | Behaviour |
|---|---|
| Below full scale | Output is bit for bit the same as with the limiter off |
| Over full scale | The level is pulled down instead of the wave being cut; the output never passes plus or minus 1.0 |
| After an over | The level comes back in about 0.6 s and is then exact again |
| Latency | None (no lookahead), so the plugin reports none |
| Loudness | A hot program is quieter than on the hardware while the limiter acts |
| Turn it off | `--legacy-output-limiter` or `--legacy-all` (CLI and standalone app); plugin parameter `Output Limiter` (saved with the DAW project) |
| Hardware behaviour | `--firmware-master-stage` hard clips like the firmware; the limiter does not run there |

## Signal flow

```
bus sum -> master compressor -> [limiter] -> hard clamp 1.0 -> DAC one-pole -> (mono) -> output trim      Main 1-2
bus sum -----------------------> [limiter] -> hard clamp 1.0 -> output trim                                Sub 3-4
```

Each pair has its own limiter, linked between its two channels (the stereo image does not move). With outputs 3 and 4 used as two mono sends, an over on one also lowers the other.

## Equations

Per frame, with `T = max(1, trim_l, trim_r)` (a trim boost after the stage), `p = max(|l|, |r|)`, `need = 1 / (p T)` if `p T > 1`, else 1:

| Case | Gain `g` | Hold |
|---|---|---|
| `need < 1` and `need <= g` | `need` (instant attack) | reload 20 ms |
| else, `g < 1`, hold running | `min(g, need)` | count down |
| else, `g < 1` | `min(g + (1 - g) k, need)`, `k = 1 - exp(-1 / (0.1 fs))`; `g = 1` once `1 - g < 0.001` | 0 |
| `g = 1` | frame untouched | |

`out = clamp(g x, -1/T, 1/T)`; the clamp only catches rounding.

| Constant | Value | Status |
|---|---|---|
| Ceiling | 1.0 | ASSUMED (the level of the clamp it protects, D338) |
| Hold | 20 ms | ASSUMED, confirm by ear |
| Release time constant | 100 ms | ASSUMED, confirm by ear |
| Snap to unity | 0.001 (0.009 dB) | ASSUMED |

## Limits

- Zero latency means the first rise over full scale is held at the ceiling sample by sample, like a short clip, before the gain settles. A lookahead would avoid it at the price of latency.
- The standalone app's 0.85 output volume and a host's gain come after the engine.

## Causes stay visible

`MasterBus::clamped_frames` counts the frames that would clip without the limiter, on or off: Main, Sub and trim boosts. It feeds the GUI meter (`clamped N`), `ns4 bench --gui` (`master clamp hit`) and `program_sweep` (`clamped_frames`). Programs on which the limiter acts: [output-limiter-programs](../research/output-limiter-programs.md).

## Real time

No allocation, lock or I/O; two small `Copy` states in `MasterBus`.

## Code and tests

| Item | Where |
|---|---|
| Limiter | `crates/nord-core/src/fx/output_limiter.rs` |
| Wiring, counter | `crates/nord-core/src/fx/master.rs` (`process_frame_trimmed`, `sub_frame`) |
| Option | `FirmwareOptions::output_limiter` |
| Plugin parameter | `fwx_output_limiter` |

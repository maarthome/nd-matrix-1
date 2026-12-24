# Wah PED and Pump PED: what the pedal does

- **Checked:** 2026-12-24
- **Sources:** Nord Stage 4 manual p.49, p.60 and its MIDI list; [fx-mod-types](fx-mod-types.md) s7 (the WAH and PUMP routines, verified against the DSP oracle); the engine code.
- **Question:** what moves the position of the PED variations of Mod 1, and what happens with no pedal?

## Findings

| Item | Finding | Tag |
|---|---|---|
| Wah PED pedal | An expression pedal on Ctrl Ped; with none connected the Rate knob sets the position (manual p.49) | ASSUMED for the ARM: not run |
| Wah routine | Type 9 reads the position word `c[-16]`, the value of the rate id ([fx-mod-types](fx-mod-types.md) s7) | VERIFIED routine |
| Engine before | A program load wrote the Control Pedal value, 0 when no pedal had moved | VERIFIED (code) |
| Pump PED pedals | Triple Pedal Left or Middle, or the Foot Switch jack, set to Pump; CC 87 "Mod 1 Pump Pedal" (manual p.49, p.60) | ASSUMED for the ARM: not run |
| Engine before | CC 87 was not handled and no chain read the pedal value | VERIFIED (code) |
| What a press does | Type 11 caps the PUMP phase below full (`0x7F000000`) and the phase restarts when a counter changes: one duck per press fits that | ASSUMED |

## Engine

| Switch (off by default) | Behaviour |
|---|---|
| `--fx-wah-ped-rest` | A program load puts a PED wah at the Rate knob until a Control Pedal value has arrived; from then on the pedal wins |
| `--fx-pump-ped` | A loaded type 11 is a PED unit: it ducks once per rising edge of the pump pedal, through the engine pump model (duck length from the stored rate) instead of the firmware stage |

CC 87 is now read with or without the switch; only a PED Pump uses it. Both work whether the switch is set before or after the program load, and a rate edit keeps the Pump PED unit. The switches are not in the census list: they need pedal events.

## Implications

Neither switch is checked against an ARM run or the instrument.

## Follow-ups

- ARM run: a type 9 program, the rate word at load and after CC 11; a type 11 program, what CC 87 writes.

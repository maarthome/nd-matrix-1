---
# ns4-pmpd
title: Pump pedal drives a panel Mod 1 Pump in PED mode (opt-in)
status: completed
type: feature
priority: normal
created_at: 2026-12-27T00:00:00Z
updated_at: 2026-12-27T00:00:00Z
---

## Context

Triple Pedal audit: a Mod 1 set to Pump with PED on the panel never received the pedal; only a
loaded program's Pump PED did, under `--fx-pump-ped`.

## Higher Goal

The pedal functions of the manual work from the panel.

## Acceptance Criteria

- [x] With `--fx-pump-ped`, a pedal press ducks a panel Pump PED
- [x] Off by default, unchanged
- [x] Test, spec, research note

## Out of Scope

Making the switch a default; a firmware trace of the panel case.

## Summary of Changes

`set_pump_pedal` writes the position of panel Pump PED units when `FirmwareFx::pump_ped` is on.

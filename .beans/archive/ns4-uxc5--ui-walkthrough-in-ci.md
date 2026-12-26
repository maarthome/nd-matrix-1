---
# ns4-uxc5
title: 'UI walkthrough and CLAP validation in CI'
status: completed
type: task
priority: normal
created_at: 2026-12-26T16:30:00Z
updated_at: 2026-12-26T16:30:00Z
---

## Context
The UX pass was manual; the owner asked whether it can run in CI.

## Higher Goal
Dead controls and host contract breaks are caught on every pull request.

## Acceptance Criteria
- [x] Every button, knob and fader answers (tests/ux_walkthrough.rs); clap-validator runs on the Linux bundle.

## Out of Scope
Image snapshots, pluginval, the plugin editor.

## Summary of Changes
AccessKit names for painted controls, the walkthrough test, check_clap_validator.py and the CI steps.

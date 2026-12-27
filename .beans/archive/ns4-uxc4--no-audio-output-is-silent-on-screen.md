---
# ns4-uxc4
title: 'Standalone says Ready with no audio output'
status: completed
type: bug
priority: normal
created_at: 2026-12-26T16:30:00Z
updated_at: 2026-12-26T16:30:00Z
---

## Context
With no output stream the status line read Ready and nothing on the main screen showed an error.

## Higher Goal
A silent app says why.

## Acceptance Criteria
- [x] A strip with the error and a way to Settings, only when no stream is open (audio_devices test).

## Out of Scope
Other findings of the same UX pass (docs/research/gui-ux-audit-2.md).

## Summary of Changes
show_no_output_notice, called from main.rs; gui-audio spec.

---
# ns4-cl1k
title: 'The app loads a command line program like a dropped one and starts without the B3 click burst'
status: completed
type: bug
priority: normal
created_at: 2026-12-27T16:00:00Z
updated_at: 2026-12-27T16:00:00Z
---

## Context
A program loaded in the v0.1.19 app did not match a hardware recording of it, or seemed only partly loaded.

- `nd-matrix-1 file.ns4p` applied the program without its samples and pianos (drag and drop was right).
- The app played the synthetic B3 key click, a noise burst the firmware does not have. It stood far above anything in the recording.

## Done
- [x] A command line program file opens like a dropped one, after the backups.
- [x] The app starts with the B3 burst off; `--organ-key-click on` and `--legacy-all` keep it. Engine, renderers and plugin unchanged.

## Left open
- `ns4 render-patch file.ns4p` without `--backup` ignores the saved library.
- B3 + Cathedral sits lower against B3 alone than in the recording (indication only).
- The firmware Leslie tail is cut after note off when the burst is off (the organ layer goes idle).

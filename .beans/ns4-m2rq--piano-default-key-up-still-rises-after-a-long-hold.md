---
# ns4-m2rq
title: 'Piano: the default key-up still rises after a long hold'
status: todo
type: bug
priority: normal
created_at: 2026-12-26T23:30:00Z
updated_at: 2026-12-26T23:30:00Z
---

## Context
Left over from issue 1721. The default key-up is `0.30 * level`, whatever the note has faded to. Since D1726 held notes fade faster: after a 4 s hold the release is 8 to 28 dB over the level before it ([piano-keyup-release-swell](../docs/research/piano-keyup-release-swell.md) s3).

## Higher Goal
Releases that decay like the instrument's.

## Acceptance Criteria
- [ ] A recording or firmware trace says how the key-up level follows the held time
- [ ] Default release does not rise above the instrument's after a long hold

## Out of Scope
Tuning a level to one clip.

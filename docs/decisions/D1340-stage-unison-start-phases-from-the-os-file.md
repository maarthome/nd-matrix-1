### D1340. Stage Unison starts MULTI and SUPER from the firmware's phase tables

- **Status:** proposed 2026-12-23 (decided when the PR is merged)
- **Decided by:** task from the coordinating session of the repository owner's synth work; the merge decides.
- **Context:** under `--synth-stage-unison` ([D1334](D1334-stage-unison-plays-lane-y-of-multi-and-super.md)) SUPER came out far wider than the LLE with the ASSUMED start phases. The DSP image holds a table of phase words per voice channel.
- **Decision:** with an OS update file named, the switch reads those tables at setup and voice slot `c` starts from channel `c`. Without a file, and without the switch, nothing changes.
- **Why:** they are the values a booted instrument plays its first note from, and five of six programs then sit within 2.7 dB of the LLE width with effects off ([synth-stage-unison](../research/synth-stage-unison.md)).
- **Alternatives:** commit the words (rejected, D128). Start every voice at phase 0 (rejected: not what the firmware holds). Let phases run on between notes (not done: the channel allocation across layers is not modelled).
- **Impact:** renders with the switch and an update file change on MULTI and SUPER. Default renders are byte-identical. Super Org Punch stays 17 dB wider than the LLE.

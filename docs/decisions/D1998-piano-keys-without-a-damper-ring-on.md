### D1998. Piano keys without a damper ring on by default

- **Status:** accepted 2026-12-28.
- **Decided by:** the porting session, under D22: the rule is verified on the ARM, its input is a file byte, and `render_hash` is unchanged.
- **Context:** Issue 1977. The engine damped every key at a release; the firmware does not damp the keys from the sound's byte `0x439` up.
- **Decision:** A release, damper lift or sostenuto lift of such a key leaves the note ringing, with no key-up sample. PANIC damps it. `--legacy-piano-top-dampers` restores the old sound.
- **Why:** `tools/arm_piano_top_keys.py` matches on three sounds, and the LLE tail at key 96 matches within 0.1 dB ([piano-top-keys](../research/piano-top-keys.md)).
- **Alternatives:** Opt-in (rejected: the old default is audibly wrong and the input is read from the user's own file). A fixed key number (rejected: it differs by sound).
- **Impact:** Acoustic pianos, Wurlitzers and one harpsichord ring on at the top. Sounds without the byte, SFZ and synthetic sounds are unchanged.

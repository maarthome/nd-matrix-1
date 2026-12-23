### D1259a. The WAVE stage reads tables by firmware wave id, and the LLE follows MODE1.SSE

- **Status:** accepted 2026-12-23.
- **Decided by:** task from the repository owner (the wavetable default, audio-remaining row 20).
- **Context:** WAVE programs did not match the LLE. The port passed the panel position as the table id. The LLE zero-extended short-word loads although the firmware sets `MODE1.SSE`. D127 (the wave bank as default) is still `proposed`.
- **Decision:** The stage reads the registry record of the program's firmware wave id and plays it at `0.4 x` the stage (D140). `Core::dm_read` sign-extends short words while `MODE1.SSE` is set. Without the user's OS file the placeholder stays; D127 is not decided here.
- **Why:** The tables the LLE uploads equal the records of the firmware ids word for word. After the SSE fix three Unison 0 programs are within 0.4 dB AC RMS of the LLE voice record ([wave-lle-p-words](../research/wave-lle-p-words.md) s4). The tables are firmware rodata and cannot be committed (D128).
- **Alternatives:** Keep zero extension and change the port to match it (rejected: it contradicts the mode the firmware sets). Commit a substitute table set (rejected: D128, and invented waves would not be the instrument's).
- **Impact:** With OS wave tables configured, WAVE programs change wave and level (+4.08 dB). LLE renders of WAVE layers change; of 26 factory programs rendered old against new, the others are bit identical. Default render without the file is unchanged. Open: Unison 2 is 7.5 dB louder than the LLE; the `MODE1.SSE` bit position is ASSUMED.

### D1711a. The bank `0x2f730c` is a sample voice EQ: no `fx/` change

- **Status:** accepted.
- **Decided by:** research task (ns4-98f3).
- **Context:** the bean expected the six rows to be LP24 / HP24 or shelf sections.
- **Decision:** Record them as one peaking EQ band per voice on PNO core 2. Change nothing under `fx/`. A port belongs to sample playback and needs its own bean.
- **Why:** note-on and audio loop of the firmware image, run in the SHARC interpreter, agree with the model ([fx-swept-bank-eq](../research/fx-swept-bank-eq.md)). The words come from the `\0sty` sample senders, not from an FX control.
- **Alternatives:** port into the sample voice now (rejected: outside this task's files, and the enable bit and dry gain are not traced).
- **Impact:** OQ21 loses its `0x2f730c` item. New bean for the port.

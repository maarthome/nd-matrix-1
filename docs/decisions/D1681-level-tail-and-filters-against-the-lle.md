### D1681. The LLE settles the organ level law, the reverb time base and the ported filter stages; no default changes here

- **Status:** proposed 2026-12-26 (merging the PR accepts it)
- **Decided by:** research task for the repository owner; the owner decides by merging.
- **Context:** OQ24, OQ86 and OQ21b asked for a real keyboard. The owner asked whether the firmware answers them ([absolute-level-tail-filter-vs-lle](../research/absolute-level-tail-filter-vs-lle.md)).
- **Decision:** (1) OQ24 is answered: the firmware applies no organ gain `K`; the chain law of [D1486](D1486-piano-and-organ-level-as-the-firmware-sets-them.md) is the level, and `K` stays only behind `--legacy-organ-level`. (2) OQ86 keeps only the analog output level for a recording. (3) OQ21b's "13.4 s against 6.7 s" is withdrawn as a reverb measure; the open item is the reverb call rate (bean `ns4-atf2`). (4) No code or default changes.
- **Why:** the LLE matches the chain level on Vox and Pipe with no extra factor, and its reverb tail halves when its FX cores run at the firmware pass rate.
- **Alternatives:** Port the reverb rate here (rejected: needs a choice of rate conversion, an unported piano routine and a sweep). Edit [OPEN-QUESTIONS](../OPEN-QUESTIONS.md) here (deferred: pull request 1673 changes it).
- **Impact:** documentation, data and beans only. `docs/OPEN-QUESTIONS.md` still lists OQ24 until a later change removes it.

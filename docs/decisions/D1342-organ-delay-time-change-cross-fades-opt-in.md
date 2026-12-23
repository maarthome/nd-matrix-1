### D1342. The organ delay's time change cross-fade is ported opt-in

- **Status:** proposed (accepted on merge).
- **Decided by:** pending owner review.
- **Context:** The roadmap listed the delay routine and the feedback path as open. Most parts were already ported; the firmware's handling of a time change was not.
- **Decision:** `FirmwareFx::delay_time_fade` (`--fx-delay-time-fade`), default off, runs the organ routine's two tap cross-fade in Digital mode. Piano and synth units are not changed.
- **Why:** The weight law and the mix are verified on the SHARC oracle ([fx-delay-fade](../research/fx-delay-fade.md)). The piano and synth time goes through another ARM path that is not decoded.
- **Alternatives:** Apply the fade to every unit (rejected: no words reach the FX core for them). Make it the default (rejected: no flips in this task).
- **Impact:** `fx/fw_delay_fade.rs`, `fx/delay.rs`, one switch, `tools/fx_delay_fade.py`, spec and ROADMAP. Default render unchanged. No factory program renders differently unless the delay time is changed while it plays.

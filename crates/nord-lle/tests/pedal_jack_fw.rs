//! The firmware's startup read of the sustain pedal jack on the user's own OS v1.66 images.
//! Returns early without `NS4_LLE_DIR` (an image directory with `arm/bank0_CODE.bin` and
//! `arm/bank0_SRAM.bin`).

use nord_lle::arm::{Arm0, ArmHost};
use nord_lle::pedal_settle::JACK_SETTLE_TICKS;

/// The key manager entry every pedal level goes through (`docs/research/synth-sustped.md` s5).
const KEY_MANAGER: u32 = 0xC00C_73EC;

#[test]
fn the_jack_is_read_once_after_boot_and_before_the_settle_ticks_end() {
    let Some(dir) = std::env::var_os("NS4_LLE_DIR") else {
        return;
    };
    let arm_dir = std::path::PathBuf::from(dir).join("arm");
    let read = |n: &str| std::fs::read(arm_dir.join(n)).expect(n);
    let (code, sram) = (read("bank0_CODE.bin"), read("bank0_SRAM.bin"));
    let eeprom = std::fs::read(arm_dir.join("eeprom.bin")).ok();
    let mut arm = Arm0::boot(&code, &sram, eeprom.as_deref()).expect("boot");
    arm.call_count(KEY_MANAGER, true).expect("a machine");
    let mut calls = |ticks: u64| {
        for _ in 0..ticks {
            arm.tick().expect("ARM0 runs");
        }
        arm.call_count(KEY_MANAGER, false).expect("a machine").0
    };
    let by_settle = calls(JACK_SETTLE_TICKS);
    assert!(by_settle > 0, "no jack reading in the settle ticks");
    assert_eq!(
        calls(10_000),
        by_settle,
        "a jack reading after the settle ticks"
    );
}

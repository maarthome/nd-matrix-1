//! Analog inputs on the user's own firmware images. Returns early when `target/fw_unpacked` (or
//! `NS4_FW_DIR`) is absent; the wheel check also needs `NS4_STORE_TEMPLATE` and the factory backup.

use nord_core::lle_io::PanelEvent;
use nord_lle::arm::{Arm0, ArmHost};
use nord_lle::{panel_analog, program_store};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// `(path, comm, address)` to the last value sent.
type Words = BTreeMap<(u8, u8, u32), u32>;

fn root(p: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(p)
}

fn images() -> Option<(Vec<u8>, Vec<u8>)> {
    let dir =
        std::env::var("NS4_FW_DIR").map_or_else(|_| root("target/fw_unpacked"), PathBuf::from);
    let read = |n: &str| std::fs::read(dir.join(n)).ok();
    Some((read("bank0_CODE.bin")?, read("bank0_SRAM.bin")?))
}

fn run(arm: &mut Arm0, ticks: u32) -> Words {
    let mut out = Vec::new();
    for _ in 0..ticks {
        arm.tick().expect("ARM0 runs");
        arm.take_messages(&mut out);
    }
    out.iter()
        .map(|m| ((m.path, m.comm, m.word1), m.word2))
        .collect()
}

fn turn(arm: &mut Arm0, id: u16, raw: u8) {
    let value = u16::from(raw) << 8;
    assert!(arm.panel(PanelEvent::Analog { id, value }));
}

#[test]
fn master_level_is_the_square_of_the_seven_bit_sample() {
    let Some((code, sram)) = images() else {
        return;
    };
    let mut arm = Arm0::boot(&code, &sram, None).expect("boot");
    run(&mut arm, 600);
    // the FX core 1 master word DM(0xB6518), as the ARM addresses it (tools/arm_master_level.py)
    let word = (2, 0, 0x282D_9460);
    for raw in [200u8, 100, 255, 40, 0] {
        turn(&mut arm, panel_analog::MASTER_LEVEL, raw);
        let sent = run(&mut arm, 100)[&word];
        let v = f32::from(raw >> 1) / 127.0;
        assert!((f32::from_bits(sent) - v * v).abs() < 1e-6, "raw {raw}");
    }
}

#[test]
fn the_panel_wheel_sends_what_midi_cc1_sends() {
    let (Some((code, sram)), Ok(template)) = (images(), std::env::var("NS4_STORE_TEMPLATE")) else {
        return;
    };
    let template = std::fs::read(template).expect("template");
    let backup = std::env::var("NS4_FACTORY_BACKUP").map_or_else(
        |_| root(".reference/Nord Stage 4 Factory Restore RevK v1.66.ns4b"),
        PathBuf::from,
    );
    if !backup.exists() {
        return;
    }
    // factory programs with a wheel morph: E:45 `Vibra-Spin Whl`, C:42 `EP Chop Whl`
    for (bank, location) in [(4, 28), (2, 25)] {
        let image = program_store::from_backup(&template, &backup, bank, location).unwrap();
        let boot = || {
            let mut arm = Arm0::boot(&code, &sram, Some(&image)).expect("boot");
            run(&mut arm, 3000);
            arm
        };
        let (mut panel, mut midi) = (boot(), boot());
        turn(&mut panel, panel_analog::WHEEL, 254);
        midi.midi(&[0xB0, 1, 127]);
        let (from_panel, from_midi) = (run(&mut panel, 600), run(&mut midi, 600));
        assert!(!from_midi.is_empty());
        assert_eq!(from_panel, from_midi, "bank {bank} location {location}");
    }
}

//! The ARM runs its own FX stage pump: no harness call starts it (bean ns4-xic0,
//! `docs/research/lle-fx-pump-start.md`). With empty stage pools the pump runs and writes nothing;
//! with the pool counts served from the DSP images it writes the stages itself, at boot and after
//! an effect edit.
//!
//! Needs local, never committed data (D20, D128); without it the test prints `SKIPPED` and passes:
//! `NS4_LLE_DIR=DIR` with `arm/{bank0_CODE.bin,bank0_SRAM.bin,eeprom.bin}` (v1.66, the EEPROM
//! holds "B3 Old Forest") and `{PNO,FX}/core{1,2}_sram.bin`.
//!
//! ```text
//! NS4_LLE_DIR=$PWD/.reference/img cargo test --release -p nord-lle --test fx_pump_self_start -- --nocapture
//! ```
use nord_arm::machine::Hook;
use nord_lle::arm::{Arm0, ArmHost};
use nord_lle::fx_install_at::PUMP_FN;
use nord_lle::fx_unit_edit::{apply, Edit};
use nord_lle::load::{read_dir, Images};
use std::path::{Path, PathBuf};

/// VERIFIED (disassembly, `docs/research/lle-fx-stage-install.md` s1): the three writers of
/// word 0 of a stage record, v1.66.
const WRITERS: [u32; 3] = [0xC021_D928, 0xC021_DA80, 0xC021_DC14];
/// VERIFIED (`docs/research/arm-edit-params.csv`): `Edt_Effects_kRvbEnable`.
const RVB_ENABLE: u32 = 0x1B8;
/// ASSUMED: ARM ticks long enough for the boot recall, a program change or an edit to settle.
const SETTLE: u64 = 1500;

fn dir() -> Option<PathBuf> {
    let d = PathBuf::from(std::env::var("NS4_LLE_DIR").ok()?);
    let need = [
        "arm/bank0_CODE.bin",
        "arm/bank0_SRAM.bin",
        "arm/eeprom.bin",
        "PNO/core1_sram.bin",
        "PNO/core2_sram.bin",
        "FX/core1_sram.bin",
        "FX/core2_sram.bin",
    ];
    need.iter().all(|f| d.join(f).exists()).then_some(d)
}

fn boot(images: &Images, pools: bool) -> Arm0 {
    let im = images.arm.as_ref().expect("ARM images");
    let dm = nord_lle::boot_pools::pool_dm(images);
    Arm0::boot_with(&im.code, &im.sram, im.eeprom.as_deref(), |m| {
        for pc in WRITERS.into_iter().chain([PUMP_FN]) {
            m.add_hook(pc, Hook::Count);
        }
        if pools {
            assert!(nord_lle::boot_pools::install(m, dm), "v1.66 image expected");
        }
    })
    .unwrap()
}

/// `(pump entries, stage writer entries)` after `SETTLE` more ticks; no host pump call.
fn settle(arm: &mut Arm0) -> (u64, u64) {
    let mut msgs = Vec::new();
    for _ in 0..SETTLE {
        arm.tick().unwrap();
        arm.take_messages(&mut msgs);
    }
    let m = arm.machine_dbg().unwrap();
    let hits = |pc: &u32| m.hit_counts.get(pc).map_or(0, |e| e.0);
    (hits(&PUMP_FN), WRITERS.iter().map(hits).sum())
}

fn reverb_off_on(arm: &mut Arm0) {
    for value in [0, 1] {
        let m = arm.machine_dbg().unwrap();
        let edit = Edit {
            id: RVB_ENABLE,
            value,
        };
        assert!(apply(m, &[edit]) > 0, "no unit owns the reverb enable");
        settle(arm);
    }
}

fn images(d: &Path) -> Images {
    read_dir(d).unwrap()
}

#[test]
fn the_arm_starts_its_pump_and_only_the_empty_pools_keep_the_stages_unwritten() {
    let Some(d) = dir() else {
        println!("SKIPPED: NS4_LLE_DIR with the v1.66 images is not set");
        return;
    };
    let images = images(&d);

    let mut arm = boot(&images, false);
    let at_boot = settle(&mut arm);
    arm.midi(&[0xC0, 1]);
    let changed = settle(&mut arm);
    reverb_off_on(&mut arm);
    let edited = settle(&mut arm);
    println!("empty pools: boot {at_boot:?} program change {changed:?} edits {edited:?}");
    assert!(at_boot.0 > 0 && changed.0 > at_boot.0 && edited.0 > changed.0);
    assert_eq!(edited.1, 0, "no free slot, no stage write");

    let mut arm = boot(&images, true);
    let at_boot = settle(&mut arm);
    reverb_off_on(&mut arm);
    let edited = settle(&mut arm);
    println!("served pools: boot {at_boot:?} edits {edited:?}");
    assert!(at_boot.1 > 0, "the recall installs stages by itself");
    assert!(edited.1 > at_boot.1, "an edit installs a stage by itself");
}

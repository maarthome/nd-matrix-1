//! The B3 stage's audio with the ARM's key routines (`--b3-voice-alloc on`) against the SHARC
//! oracle (bean `ns4-b3sc`).
//!
//! The oracle is the `nord-sharc` interpreter running the generator `0x121BBE` and processor
//! `0x121E2B` out of the PNO core 1 image of the user's OS update file, the entry points and
//! register presets of `sharc-chain`. It starts from the stage's DM window and then gets every
//! word the key events write, so both sides are fed the same words; the routines' own state is
//! never copied across after the start. Needs `NS4_WAVE_TABLES`; the tests skip without it.
//!
//! Research: `docs/research/organ-b3-voice-alloc.md` section 5.

#![cfg(test)]

use super::{real_image, BassImage, Machine, DM_BASE, DM_LEN, GEN_PRESET, OUT_BASE, PROC_PRESET};
use crate::dsp_image;
use crate::organ::b3_bass_stage::B3BassStage;
use nord_sharc::core::Core;
use nord_sharc::harness::{boot_pno, call_once, register_code};
use std::path::Path;

/// Entry and stop `pc` of the generator and of the B3 processor (`tools/organ_b3_pass.py`).
const GEN: (u32, u32) = (0x12_1BBE, 0x12_1E28);
const PROC: (u32, u32) = (0x12_1E2B, 0x12_2293);
/// Start-up of the image, as `sharc-chain`: entry, steps and the `MODE1` bit set after it.
const ENTRY: u32 = 0x12_1007;
const BOOT_STEPS: u64 = 1_500_000;
const PEYEN: u32 = 0x20_0000;
const STEP_LIMIT: u64 = 400_000;
/// The harmonic key-downs carry the 3rd harmonic.
const THIRD: bool = true;

/// Flat core 1 SRAM of the PNO image of the OS update file.
fn pno_sram() -> Vec<u8> {
    let path = std::env::var("NS4_WAVE_TABLES").expect("set when the image loads");
    let (code, _) = dsp_image::bank0_code_and_version(Path::new(&path)).unwrap();
    let pno = dsp_image::image_of(&code, dsp_image::PNO).unwrap();
    dsp_image::ldr::core_sram(pno, 0).unwrap()
}

fn window(m: &Machine) -> Vec<u32> {
    (0..DM_LEN as u32).map(|k| m.rd(DM_BASE + k)).collect()
}

/// The oracle core, with the stage's DM window.
struct Oracle {
    core: Core,
}

impl Oracle {
    fn new(sram: &[u8], start: &[u32]) -> Self {
        let mut core = boot_pno(sram, ENTRY, BOOT_STEPS, PEYEN).unwrap();
        for (k, &w) in start.iter().enumerate() {
            // words outside the core's memory are zero in the window and are never read
            let written = core.dm_write(DM_BASE + k as u32, w);
            assert!(written.is_ok() || w == 0, "word {k:#x}");
        }
        Self { core }
    }

    /// One generator and processor call; the two output samples.
    fn step(&mut self) -> [u32; 2] {
        let (i0, i1) = (register_code("I0").unwrap(), register_code("I1").unwrap());
        for (step, preset) in [(GEN, GEN_PRESET), (PROC, PROC_PRESET)] {
            self.core.write_ureg(i0, preset.0);
            self.core.write_ureg(i1, preset.1);
            call_once(&mut self.core, step.0, step.1, STEP_LIMIT).unwrap();
        }
        [0, 2].map(|k| self.core.dm_read(OUT_BASE + k).unwrap())
    }
}

/// Stage and oracle run side by side.
struct Pair {
    stage: B3BassStage,
    oracle: Oracle,
    /// The stage's window after its last call: what differs before the next one was written by
    /// a key event, and goes to the oracle.
    seen: Vec<u32>,
    calls: usize,
    words: usize,
    differing: usize,
    peak: f32,
}

impl Pair {
    fn new(image: &BassImage) -> Self {
        let mut stage = B3BassStage::new_b3(image);
        stage.set_arm_keys(true);
        assert!(stage.arm_keys(), "the ARM key tables were found");
        let seen = window(stage.machine_mut());
        let oracle = Oracle::new(&pno_sram(), &seen);
        Self {
            stage,
            oracle,
            seen,
            calls: 0,
            words: 0,
            differing: 0,
            peak: 0.0,
        }
    }

    fn run(&mut self, calls: usize) {
        for _ in 0..calls {
            let now = window(self.stage.machine_mut());
            for (k, (&new, &old)) in now.iter().zip(&self.seen).enumerate() {
                if new != old {
                    self.oracle.core.dm_write(DM_BASE + k as u32, new).unwrap();
                    self.words += 1;
                }
            }
            let ours = self.stage.dsp_block(2);
            let theirs = self.oracle.step();
            for (a, b) in ours.iter().zip(theirs) {
                self.differing += usize::from(a.to_bits() != b);
                self.peak = self.peak.max(a.abs());
            }
            self.seen = window(self.stage.machine_mut());
            self.calls += 1;
        }
    }

    /// Words of the window that differ now.
    fn window_differences(&mut self) -> Vec<u32> {
        (0..DM_LEN as u32)
            .map(|k| DM_BASE + k)
            .filter(|&a| {
                let theirs = self.oracle.core.dm_read(a).unwrap_or(0);
                theirs != self.seen[(a - DM_BASE) as usize]
            })
            .collect()
    }

    fn check(&mut self, what: &str) {
        assert_eq!(self.differing, 0, "{what}: output samples differ");
        let words = self.window_differences();
        assert!(
            words.is_empty(),
            "{what}: {} words differ: {:x?}",
            words.len(),
            &words[..words.len().min(16)]
        );
        assert!(self.peak > 1e-4, "{what}: silent ({})", self.peak);
    }
}

/// Held, added, repeated, released and re-struck keys with `percussion` (on, fast, soft).
fn script(pair: &mut Pair, percussion: (bool, bool, bool), third: bool) {
    let drawbars = [8, 8, 8, 6, 0, 0, 0, 4, 0];
    let (on, fast, soft) = percussion;
    pair.stage.set_percussion(on, fast, soft);
    pair.stage.set_percussion_dry(on && soft);
    pair.stage.set_registration(&drawbars, third);
    pair.run(20);
    // held chord
    for key in [60, 64, 67] {
        pair.stage.note_on(key, key as i32);
    }
    pair.run(400);
    // a key added under held keys (no new percussion trigger)
    pair.stage.note_on(72, 72);
    pair.run(150);
    // a drawbar move under held keys
    pair.stage.set_registration(&[8; 9], third);
    pair.run(150);
    for key in [60, 64, 67, 72] {
        pair.stage.note_off(key);
    }
    pair.run(300);
    // one key repeated faster than its contacts
    for _ in 0..6 {
        pair.stage.note_on(48, 48);
        pair.run(9);
        pair.stage.note_off(48);
        pair.run(5);
    }
    // more keys than voices, at both ends of the manual
    for key in (36..=96).step_by(4) {
        pair.stage.note_on(key, key as i32);
        pair.run(7);
    }
    for key in (36..=96).step_by(4) {
        pair.stage.note_off(key);
        pair.run(3);
    }
    pair.run(300);
}

fn check_case(percussion: (bool, bool, bool), third: bool) {
    let Some(image) = real_image() else { return };
    let mut pair = Pair::new(&image);
    script(&mut pair, percussion, third);
    println!(
        "calls {}, event words {}, peak {}, differing samples {}",
        pair.calls, pair.words, pair.peak, pair.differing
    );
    assert!(pair.words > 500, "the key events wrote {}", pair.words);
    pair.check(&format!("{percussion:?} third {third}"));
}

#[test]
fn voice_alloc_audio_equals_the_oracle_without_percussion() {
    check_case((false, false, false), !THIRD);
}

#[test]
fn voice_alloc_audio_equals_the_oracle_with_the_second_harmonic() {
    check_case((true, false, false), !THIRD);
}

#[test]
fn voice_alloc_audio_equals_the_oracle_with_the_third_harmonic_fast_and_soft() {
    check_case((true, true, true), THIRD);
}

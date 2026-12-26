//! [`BlockEngine`] over the real `nord_lle::engine::LleEngine` (cargo feature `lle`).
//!
//! The images come from the directory named by [`DIR_ENV`] (layout in `nord_lle::load`). Nothing
//! of them is built into the plugin.

use super::live::{sustain_steps, BlockEngine};
use nord_core::engine_select::LleAvailability;
use nord_core::lle_io::{LleEvent, LleInput, LleTelemetry, TelemetrySnapshot};
use nord_lle::arm::{Arm0, ArmHost, BOOT_BUDGET};
use nord_lle::engine::{LleEngine, Precision};
use nord_lle::load::{default_routes, master_volume_message, read_dir};
use nord_lle::resample::Resampler;
use nord_lle::scheduled::ScheduledMessagesArm;
use nord_lle::tier_chips::build_tiered_chips;
use nord_lle::tiers::{ArmTier, EngineTiers, SharcTier};
use std::path::{Path, PathBuf};

/// Environment variable naming the unpacked image directory.
pub const DIR_ENV: &str = "NS4_LLE_DIR";

/// Master level sent to FX Core1 at the start (the image holds 0, which mutes the output).
///
/// ASSUMED: 127, full level, as the golden renders use.
const MASTER_LEVEL: u8 = 127;

/// The image directory, when it holds the two ARM files the engine can not start without.
pub fn image_dir(value: Option<&str>) -> Option<PathBuf> {
    let dir = PathBuf::from(value.filter(|v| !v.is_empty())?);
    let arm = dir.join("arm");
    (arm.join("bank0_CODE.bin").is_file() && arm.join("bank0_SRAM.bin").is_file()).then_some(dir)
}

/// Whether a live engine can be built in this process.
pub fn probe() -> LleAvailability {
    match image_dir(std::env::var(DIR_ENV).ok().as_deref()) {
        Some(_) => LleAvailability::Available,
        None => LleAvailability::Unavailable(format!("{DIR_ENV} names no unpacked OS images")),
    }
}

/// The engine and its resampler.
pub struct LiveEngine {
    engine: LleEngine<Box<dyn ArmHost>>,
    resampler: Resampler,
}

/// Boots the engine from `dir` for `rate` Hz (seconds of work; call on the worker).
///
/// The fast tiers (ARM superblocks, SHARC uop) give the same digests as the baseline
/// (`docs/specs/lle-engine.md`); one DSP thread, so the host keeps its cores.
pub fn build(dir: &Path, rate: u32) -> Result<LiveEngine, String> {
    let resampler = Resampler::new(rate)?;
    let images = read_dir(dir)?;
    let im = images.arm.as_ref().ok_or("ARM images missing")?;
    let chips = build_tiered_chips(&images, SharcTier::Uop)?;
    let routes = default_routes(&chips.chips);
    let arm = Arm0::boot_with_budget(
        &im.code,
        &im.sram,
        im.eeprom.as_deref(),
        true,
        BOOT_BUDGET,
        |m| {
            // no OLED mirror on an OS version without a known flush address
            let _ = nord_lle::display::install(m);
        },
    )?;
    let arm: Box<dyn ArmHost> = Box::new(ScheduledMessagesArm::new(
        Box::new(arm),
        vec![(0, master_volume_message(MASTER_LEVEL))],
    ));
    let mut engine = LleEngine::new(arm, chips.chips, routes, Precision::Exact)?;
    engine.attach_handles(chips.handles)?;
    engine.set_tiers(EngineTiers {
        arm: ArmTier::Superblock,
        sharc: SharcTier::Uop,
    })?;
    engine.prepare_block();
    Ok(LiveEngine { engine, resampler })
}

impl LleInput for LiveEngine {
    fn handle_event(&mut self, event: LleEvent) {
        self.engine.handle_event(sustain_steps(event));
    }
}

impl LleTelemetry for LiveEngine {
    fn fill_telemetry(&self, out: &mut TelemetrySnapshot) {
        self.engine.fill_telemetry(out);
    }
}

impl BlockEngine for LiveEngine {
    fn render_block(&mut self, left: &mut [f32], right: &mut [f32]) -> usize {
        self.engine
            .process_block(&mut self.resampler, left, right)
            .frames
    }

    fn fault(&self) -> Option<&str> {
        self.engine.fault()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_directory_without_arm_images_is_not_an_engine() {
        assert_eq!(image_dir(None), None);
        assert_eq!(image_dir(Some("")), None);
        assert_eq!(image_dir(Some(env!("CARGO_MANIFEST_DIR"))), None);
        assert!(build(Path::new(env!("CARGO_MANIFEST_DIR")), 48_000).is_err());
        assert!(build(Path::new("/nonexistent"), 48_000).is_err());
    }

    /// Real images (`NS4_LLE_DIR`), skipped without them.
    #[test]
    fn the_real_engine_fills_blocks_and_reports_its_speed() {
        let Some(dir) = image_dir(std::env::var(DIR_ENV).ok().as_deref()) else {
            nord_testskip::skip(format_args!("{DIR_ENV} not set"));
            return;
        };
        let mut e = build(&dir, 48_000).unwrap();
        let (mut l, mut r) = ([0.0f32; 64], [0.0f32; 64]);
        e.handle_event(LleEvent::NoteOn {
            channel: 0,
            note: 60,
            velocity: 100,
        });
        let t = std::time::Instant::now();
        for _ in 0..16 {
            assert_eq!(e.render_block(&mut l, &mut r), 64);
        }
        let slowdown = t.elapsed().as_secs_f64() / (16.0 * 64.0 / 48_000.0);
        eprintln!("live engine: {slowdown:.1}x slower than real time");
        assert_eq!(e.fault(), None);
        assert!(l.iter().chain(&r).all(|v| v.is_finite()));
    }
}

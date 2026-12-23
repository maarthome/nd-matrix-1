//! The piano timbre filter (`Edt_Pno_kEq`) as the firmware plays it: an eleven biquad cascade on
//! the layer's stereo sum, per timbre mode, opt-in (`--firmware-piano-timbre`, D22). It covers the
//! Clav rockers (modes below `0x10`) and the generic and Electric modes `0x10..=0x1A`, which also
//! have a per-note gain (`piano/timbre_gain.rs`).
//!
//! Evidence: `docs/research/piano-timbre-gain.md` section 7, spec `docs/specs/piano-engine.md`.
//! The ARM routine `0xC00B29E8` sends the 55 word row of the mode from a ROM table (at
//! `0xC02AE850`, v1.66) to the sample DSP, twice per layer (left, right), and clears the filter
//! state. The DSP's filter descriptors run twelve biquads of seven words (five coefficients, two
//! states) from the layer mix to the layer output; the first is unity in every run checked.
//!
//! | Fact | Tag |
//! |---|---|
//! | The sent words equal the ROM row of the mode, both copies (the eight Clav modes and `0x10..=0x1A`, four layers) | VERIFIED (`tools/arm_piano_timbre.py filter`, ARM run with the mode written into the request, v1.66) |
//! | Word order `b0, b1, a1, b2, a2`, `y = b0 x + b1 x1 + b2 x2 + a1 y1 + a2 y2` | ASSUMED: inferred by elimination (the only placement of the feedback words that is stable for all 96 non-unity sections of modes `0..=0x1A`), not compared with accelerator or hardware output |
//! | The cascade runs on the layer mix in the IIR accelerator | ASSUMED: read from the DSP data image (descriptors, buffer pointers) |
//! | The sample DSP runs at [`FIRMWARE_FRAME_RATE_HZ`] | ASSUMED (measured for the other DSP images) |
//!
//! The table is read at setup time from the user's own OS update file (`NS4_WAVE_TABLES`, D128);
//! nothing of it is stored here. Without the file the engine keeps its timbre contour (D22).

use std::path::Path;
use std::sync::Arc;

use super::timbre_gain::{mode_for_class, raw_of};
use super::{PianoLayer, PianoTimbre};
use crate::cbin::piano_preset::timbre_bits;
use crate::dsp_image::{self, cache::ImageCache};
use crate::engine::Stage4Engine;
use crate::organ::FIRMWARE_FRAME_RATE_HZ;

/// `.npno` class byte (`+0x44`) of the Clavinet sounds (VERIFIED, `piano-timbre-gain.md` s4).
pub const CLAV_CLASS: u8 = 4;
/// Firmware timbre mode of each `kEq` value `0..=7` on a class 4 sound.
///
/// VERIFIED: the control flow of the handler `0xC011EC2C` / `0xC00B281C`, read from the code.
pub const CLAV_MODES: [u8; 8] = [0x0, 0x1, 0x4, 0x5, 0x8, 0x9, 0xC, 0xF];

/// Filter rows of the table: modes `0..=0x1A`.
///
/// VERIFIED: `0x1A` is the highest timbre mode the handler selects (`piano-timbre-gain.md` s2, s7.1).
const MODES: usize = 0x1B;
/// VERIFIED: sections `1..=11` of the DSP block come from the row (`piano-timbre-gain.md` s7.1,
/// `tools/arm_piano_timbre.py filter`: 0 words differ).
const SECTIONS: usize = 11;
/// VERIFIED: coefficient words of one section in the row (same check as [`SECTIONS`]).
const WORDS: usize = 5;
/// VERIFIED: 55 words per mode (`tools/arm_piano_timbre.py filter`).
const ROW_BYTES: usize = SECTIONS * WORDS * 4;
/// VERIFIED: size of the whole table, derived from [`MODES`] and [`ROW_BYTES`].
const BYTES: usize = MODES * ROW_BYTES;
/// `bank0_CODE` byte offsets of the table for OS v1.66 and v1.68.
///
/// VERIFIED: located in both images, content identical (fingerprint below).
const OFFSETS: [usize; 2] = [0x2A_E850, 0x2A_EBB8];
/// FNV-1a 64 of the 27 rows (a check value, not firmware content).
///
/// VERIFIED: equal for the v1.66 and v1.68 rows; `a_reserved_engine_takes_the_switch_from_apply_exact`
/// loads a named OS update file only when it matches.
const TABLE_FNV: u64 = 0x3633_eb46_ad78_94cd;

/// Firmware words of one biquad section, `b0, b1, a1, b2, a2`.
type Words = [f32; WORDS];

/// The filter rows, indexed by the firmware timbre mode.
pub struct TimbreFilterTable {
    rows: [[Words; SECTIONS]; MODES],
}

// no derive: a debug dump must not print firmware table words
impl std::fmt::Debug for TimbreFilterTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TimbreFilterTable")
    }
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

impl TimbreFilterTable {
    /// Reads the table from an unpacked `bank0_CODE`.
    pub fn from_code(code: &[u8]) -> Result<Self, String> {
        for at in OFFSETS {
            let Some(block) = code.get(at..at + BYTES) else {
                continue;
            };
            if fnv1a64(block) != TABLE_FNV {
                continue;
            }
            let word =
                |i: usize| f32::from_le_bytes([block[i], block[i + 1], block[i + 2], block[i + 3]]);
            let rows = std::array::from_fn(|mode| {
                let row = mode * ROW_BYTES;
                std::array::from_fn(|s| std::array::from_fn(|w| word(row + 4 * (WORDS * s + w))))
            });
            return Ok(Self { rows });
        }
        Err("Piano timbre filter table not found (OS v1.66 and v1.68 are known)".into())
    }

    fn from_file(path: &Path) -> Result<Self, String> {
        Self::from_code(&dsp_image::bank0_code(path)?)
    }
}

static CACHE: ImageCache<TimbreFilterTable> = ImageCache::new();

/// The table of the file `value` names (the `NS4_WAVE_TABLES` text), read once per file; `Ok(None)`
/// when no file is named. Setup time only: it can read the file and takes a lock.
pub fn load(value: Option<&str>) -> Result<Option<Arc<TimbreFilterTable>>, String> {
    CACHE.get(value, TimbreFilterTable::from_file)
}

/// With the switch on, hands the table to the piano layers ([`attach`]). Setup time only.
pub(crate) fn apply(engine: &mut Stage4Engine, on: bool, env: Option<&str>) {
    if on {
        attach(engine, env);
    }
}

/// Reads the table and hands it to both piano layers, where it waits for the switch: a real-time
/// host moves the switch with `apply_exact` on the audio thread, which reads no file, so
/// `Stage4Engine::reserve_audio_stages` calls this while the engine is built. Without a usable file
/// the layers keep the engine contour.
pub(crate) fn attach(engine: &mut Stage4Engine, env: Option<&str>) {
    let Ok(Some(table)) = load(env) else {
        return;
    };
    engine.piano_a.set_timbre_filter_table(Some(table.clone()));
    engine.piano_b.set_timbre_filter_table(Some(table));
}

/// One section at the host rate (transposed direct form II).
#[derive(Debug, Clone, Copy, Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
}

impl Biquad {
    /// Moves a section designed at the firmware rate to another rate with the all-pass
    /// substitution `z^-1 = (k + w) / (1 + k w)`, `k = (1 - r) / (1 + r)`, `r = host / firmware`
    /// (bilinear map through the analog prototype: DC and Nyquist gains and stability are kept;
    /// `k = 0` at the firmware rate).
    fn retuned(words: Words, k: f64) -> Self {
        let [b0, b1, a1, b2, a2] = words.map(f64::from);
        let k2 = k * k;
        let d0 = 1.0 - a1 * k - a2 * k2;
        Self {
            b0: ((b0 + b1 * k + b2 * k2) / d0) as f32,
            b1: ((2.0 * k * b0 + (1.0 + k2) * b1 + 2.0 * k * b2) / d0) as f32,
            b2: ((k2 * b0 + k * b1 + b2) / d0) as f32,
            a1: (-(2.0 * k - a1 * (1.0 + k2) - 2.0 * k * a2) / d0) as f32,
            a2: (-(k2 - a1 * k - a2) / d0) as f32,
        }
    }

    #[inline]
    fn run(&self, x: f32, state: &mut [f32; 2]) -> f32 {
        let y = self.b0 * x + state[0];
        state[0] = self.b1 * x + self.a1 * y + state[1];
        state[1] = self.b2 * x + self.a2 * y;
        // decayed tails must not turn into denormals
        for s in state {
            if s.abs() < 1e-20 {
                *s = 0.0;
            }
        }
        y
    }
}

/// Filter of one piano layer. No allocation after [`Self::set_table`].
#[derive(Debug, Clone, Default)]
pub(super) struct TimbreFilter {
    table: Option<Arc<TimbreFilterTable>>,
    /// `(mode, sample rate bits)` the sections were built for.
    built_for: Option<(u8, u32)>,
    sections: [Biquad; SECTIONS],
    /// Number of non-unity sections kept at the front of `sections`.
    used: usize,
    state: [[[f32; 2]; SECTIONS]; 2],
}

impl TimbreFilter {
    pub(super) fn set_table(&mut self, table: Option<Arc<TimbreFilterTable>>) {
        // the same table again (options re-sent during a held note) keeps the states
        if matches!((&self.table, &table), (Some(a), Some(b)) if Arc::ptr_eq(a, b)) {
            return;
        }
        self.table = table;
        self.built_for = None;
    }

    fn build(&mut self, mode: u8, sample_rate: f32) {
        let Some(table) = &self.table else {
            return;
        };
        let r = f64::from(sample_rate) / FIRMWARE_FRAME_RATE_HZ;
        let k = (1.0 - r) / (1.0 + r);
        self.used = 0;
        let Some(row) = table.rows.get(usize::from(mode)) else {
            return;
        };
        for &words in row {
            if words != [1.0, 0.0, 0.0, 0.0, 0.0] {
                self.sections[self.used] = Biquad::retuned(words, k);
                self.used += 1;
            }
        }
        // the firmware clears the states with every new row
        self.state = [[[0.0; 2]; SECTIONS]; 2];
        self.built_for = Some((mode, sample_rate.to_bits()));
    }

    /// No filter played this frame: the next one starts from cleared states, as every row the
    /// firmware sends does.
    pub(super) fn idle(&mut self) {
        self.built_for = None;
    }

    pub(super) fn process(&mut self, mode: u8, sample_rate: f32, x: [f32; 2]) -> [f32; 2] {
        if self.built_for != Some((mode, sample_rate.to_bits())) {
            self.build(mode, sample_rate);
        }
        let sections = &self.sections[..self.used];
        let mut out = x;
        for (y, states) in out.iter_mut().zip(&mut self.state) {
            for (section, state) in sections.iter().zip(states) {
                *y = section.run(*y, state);
            }
        }
        out
    }
}

impl PianoLayer {
    /// Switches the firmware timbre (`--firmware-piano-timbre`): the per-note gain tables of the
    /// generic and Electric modes and, when a table is installed ([`attach`]), the timbre filter. Reads
    /// nothing, so a host may call it on the audio thread.
    pub fn set_firmware_piano_timbre(&mut self, on: bool) {
        if on != self.firmware_timbre_gain {
            self.firmware_timbre_gain = on;
            // the states of the last time it ran are stale
            self.timbre_filter.built_for = None;
        }
    }

    /// Selects a timbre from a panel or host control. A change replaces the stored rocker value
    /// ([`PianoLayer::timbre_rocker`]) with the canonical one, so returning to the old timbre does
    /// not bring a program's rocker value back, in the sound or in an export.
    pub fn set_timbre(&mut self, timbre: PianoTimbre) {
        if timbre != self.timbre {
            self.timbre = timbre;
            self.timbre_rocker = Some(timbre_bits(timbre, None) as u8);
        }
    }

    /// Keeps the filter table with the engine when `other`, the layer this one replaces, is
    /// swapped out: a state captured by another engine may have none. The filter states stay with
    /// the layer when both hold the same table, so a swap and swap back restores them. Moves the
    /// `Arc`s only (no allocation, no drop), so the audio thread may call it.
    pub(crate) fn swap_engine_owned(&mut self, other: &mut PianoLayer) {
        let (mine, theirs) = (&mut self.timbre_filter, &mut other.timbre_filter);
        let same = matches!((&mine.table, &theirs.table), (Some(a), Some(b)) if Arc::ptr_eq(a, b));
        std::mem::swap(&mut mine.table, &mut theirs.table);
        if !same {
            mine.idle();
        }
    }

    /// The installed filter table.
    #[cfg(test)]
    pub(crate) fn timbre_filter_table(&self) -> Option<Arc<TimbreFilterTable>> {
        self.timbre_filter.table.clone()
    }

    /// Installs a timbre filter table (`None` removes it).
    pub fn set_timbre_filter_table(&mut self, table: Option<Arc<TimbreFilterTable>>) {
        self.timbre_filter.set_table(table);
    }

    /// The firmware timbre mode whose filter plays on this layer, `None` when the opt-in is off,
    /// there is no table or the mode has no row.
    ///
    /// The Clav class takes its mode from the stored rocker value ([`CLAV_MODES`]); the other
    /// classes use [`mode_for_class`], the same map as the per-note gain.
    pub(super) fn timbre_filter_mode(&self) -> Option<u8> {
        if !self.firmware_timbre_gain || self.timbre_filter.table.is_none() {
            return None;
        }
        let class = self
            .sound
            .as_ref()
            .and_then(|sound| sound.firmware_level.as_ref())
            .map(|model| model.class());
        if class == Some(CLAV_CLASS) {
            let raw = timbre_bits(self.timbre, self.timbre_rocker) as usize;
            Some(CLAV_MODES[raw & 7])
        } else {
            mode_for_class(class, raw_of(self.timbre))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::piano::npno_level::{test_image, NpnoLevel};
    use crate::piano::NpnoSound;
    use crate::render_opts_wave::WAVE_TABLES_ENV;

    /// ASSUMED: synthetic test row, the identity section under the assumed word order (s7.2).
    const UNITY: Words = [1.0, 0.0, 0.0, 0.0, 0.0];

    /// Mode 1 (Clav `kEq` 1): first order high pass; mode `0xC` (`kEq` 6): half gain; mode `0x10`
    /// (generic Soft): quarter gain; mode `0x15` (Electric `kEq` 3): double gain; the others unity.
    fn synthetic() -> Arc<TimbreFilterTable> {
        let mut rows = [[UNITY; SECTIONS]; MODES];
        rows[0x1][0] = [1.0, -1.0, 0.9, 0.0, 0.0];
        rows[0xC][2] = [0.5, 0.0, 0.0, 0.0, 0.0];
        rows[0x10][1] = [0.25, 0.0, 0.0, 0.0, 0.0];
        rows[0x15][3] = [2.0, 0.0, 0.0, 0.0, 0.0];
        Arc::new(TimbreFilterTable { rows })
    }

    /// Opted-in layer with a synthetic sound of file class `class` and the synthetic table.
    fn layer(class: u8, timbre: PianoTimbre) -> PianoLayer {
        let mut image = test_image(60, &[(0, 40, 0)], 0);
        image[0x44] = class;
        let mut sound = NpnoSound::new_synthetic("fw", 60, &[0.2; 256], 48_000.0);
        sound.firmware_level = NpnoLevel::parse(&image).map(Arc::new);
        let mut layer = PianoLayer::new(48_000.0);
        layer.set_sound(Some(Arc::new(sound)));
        layer.timbre = timbre;
        layer.firmware_timbre_gain = true;
        layer.set_timbre_filter_table(Some(synthetic()));
        layer
    }

    fn played(l: &mut PianoLayer) -> [f32; 2] {
        l.process_timbre(0.8, -0.4, 1.0 / 48_000.0)
    }

    #[test]
    fn the_sound_class_selects_the_mode_of_a_timbre() {
        for (class, timbre, mode) in [
            (1, PianoTimbre::Off, None),
            (1, PianoTimbre::Soft, Some(0x10)),
            (1, PianoTimbre::Mid, Some(0x11)),
            (1, PianoTimbre::Bright, Some(0x12)),
            (2, PianoTimbre::Soft, Some(0x13)),
            (3, PianoTimbre::Dyno2, Some(0x17)),
            (5, PianoTimbre::Soft, Some(0x19)),
            (CLAV_CLASS, PianoTimbre::Off, Some(0x0)),
            (CLAV_CLASS, PianoTimbre::Bright, Some(0x5)),
        ] {
            let l = layer(class, timbre);
            assert_eq!(l.timbre_filter_mode(), mode, "class {class} {timbre:?}");
        }
    }

    #[test]
    fn generic_and_electric_modes_run_their_own_rows() {
        let close = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() < 1e-6;
        let soft = played(&mut layer(1, PianoTimbre::Soft));
        assert!(close(soft, [0.2, -0.1]), "{soft:?}");
        let electric = played(&mut layer(2, PianoTimbre::Bright));
        assert!(close(electric, [1.6, -0.8]), "{electric:?}");
        // without a table the gain modes drop the engine contour and add no filter
        let mut bare = layer(1, PianoTimbre::Soft);
        bare.set_timbre_filter_table(None);
        assert_eq!(played(&mut bare), [0.8, -0.4]);
    }

    #[test]
    fn the_filter_needs_the_opt_in_and_a_table() {
        let mut l = layer(CLAV_CLASS, PianoTimbre::Soft);
        assert_eq!(l.timbre_filter_mode(), Some(1));
        l.firmware_timbre_gain = false;
        assert_eq!(l.timbre_filter_mode(), None, "default off");
        l.firmware_timbre_gain = true;
        l.set_timbre_filter_table(None);
        assert_eq!(
            l.timbre_filter_mode(),
            None,
            "no OS file keeps the engine path"
        );
    }

    #[test]
    fn switching_reads_nothing_and_keeps_the_installed_table() {
        let mut l = layer(CLAV_CLASS, PianoTimbre::Soft);
        let first = l.process_timbre(1.0, 1.0, 1.0 / 48_000.0);
        l.process_timbre(1.0, 1.0, 1.0 / 48_000.0);
        l.set_firmware_piano_timbre(false);
        assert_eq!(l.timbre_filter_mode(), None);
        l.set_firmware_piano_timbre(true);
        assert_eq!(l.timbre_filter_mode(), Some(1), "the table stayed");
        assert_eq!(
            l.process_timbre(1.0, 1.0, 1.0 / 48_000.0),
            first,
            "the states start again"
        );
    }

    /// The standalone and the plugin build the engine, then move the switch with `apply_exact`.
    /// Needs the user's OS update file.
    #[test]
    fn a_reserved_engine_takes_the_switch_from_apply_exact() {
        if std::env::var_os(WAVE_TABLES_ENV).is_none() {
            return;
        }
        let mut e = Stage4Engine::new(48_000.0);
        assert!(e.piano_a.timbre_filter.table.is_none());
        e.reserve_audio_stages();
        let o = crate::render_opts::FirmwareOptions {
            piano_timbre_gain: true,
            ..Default::default()
        };
        o.apply_exact(&mut e);
        for piano in [&e.piano_a, &e.piano_b] {
            assert!(piano.firmware_timbre_gain);
            assert!(piano.timbre_filter.table.is_some());
        }
    }

    #[test]
    fn a_pass_through_off_drops_the_old_filter_state() {
        let mut rows = [[UNITY; SECTIONS]; MODES];
        rows[0x10][0] = [1.0, -1.0, 0.9, 0.0, 0.0];
        let table = Arc::new(TimbreFilterTable { rows });
        let mut l = layer(1, PianoTimbre::Soft);
        l.set_timbre_filter_table(Some(table));
        let first = played(&mut l);
        assert_ne!(played(&mut l), first, "the row has state");
        l.set_timbre(PianoTimbre::Off);
        played(&mut l);
        l.set_timbre(PianoTimbre::Soft);
        assert_eq!(played(&mut l), first);
    }

    #[test]
    fn layer_init_keeps_the_installed_table() {
        let mut e = Stage4Engine::new(48_000.0);
        e.piano_a.set_timbre_filter_table(Some(synthetic()));
        let table = e.piano_a.timbre_filter_table().unwrap();
        e.layer_init(crate::engine::LayerInitTarget::All);
        assert!(Arc::ptr_eq(
            &e.piano_a.timbre_filter_table().unwrap(),
            &table
        ));
        assert!(e.piano_b.timbre_filter_table().is_none());
    }

    #[test]
    fn recall_and_paste_from_an_engine_without_a_table_keep_the_installed_one() {
        use crate::engine::StateMask;
        use crate::morph::LayerId;
        let mut e = Stage4Engine::new(48_000.0);
        e.piano_a.set_timbre_filter_table(Some(synthetic()));
        let table = e.piano_a.timbre_filter_table().unwrap();
        let kept = |e: &Stage4Engine| {
            e.piano_a
                .timbre_filter_table()
                .is_some_and(|t| Arc::ptr_eq(&t, &table))
        };
        // an imported Live slot is captured from a scratch engine
        let bare = Stage4Engine::new(48_000.0).capture_state();
        e.apply_state(bare.clone());
        assert!(kept(&e), "apply_state");
        let mut state = bare;
        let mask = StateMask::panel(LayerId::PianoA);
        e.swap_state(&mut state, mask);
        assert!(kept(&e), "swap_state");
        e.swap_state(&mut state, mask);
        assert!(kept(&e), "swap back");
        let mut other = Stage4Engine::new(48_000.0);
        other.copy_layer(LayerId::PianoA);
        e.clipboard = other.clipboard.take();
        e.paste_layer(LayerId::PianoA).unwrap();
        assert!(kept(&e), "paste_layer");
    }

    #[test]
    fn a_swap_and_back_keeps_the_filter_states() {
        use crate::engine::StateMask;
        use crate::morph::LayerId;
        let mut plain = layer(CLAV_CLASS, PianoTimbre::Soft);
        played(&mut plain);
        let second = played(&mut plain);
        let mut e = Stage4Engine::new(48_000.0);
        *e.piano_a = layer(CLAV_CLASS, PianoTimbre::Soft);
        assert_ne!(played(&mut e.piano_a), second, "the row has state");
        let mut state = e.capture_state();
        let mask = StateMask::panel(LayerId::PianoA);
        e.swap_state(&mut state, mask);
        e.swap_state(&mut state, mask);
        assert_eq!(played(&mut e.piano_a), second);
    }

    #[test]
    fn no_named_file_installs_nothing() {
        let mut e = Stage4Engine::new(48_000.0);
        attach(&mut e, None);
        apply(&mut e, true, Some("  "));
        assert!(e.piano_a.timbre_filter.table.is_none());
    }

    #[test]
    fn the_same_table_again_keeps_the_filter_state() {
        let mut l = layer(CLAV_CLASS, PianoTimbre::Soft);
        let table = l.timbre_filter.table.clone();
        let first = l.process_timbre(1.0, 1.0, 1.0 / 48_000.0);
        l.set_timbre_filter_table(table);
        l.set_firmware_piano_timbre(true);
        let second = l.process_timbre(1.0, 1.0, 1.0 / 48_000.0);
        assert!(second[0] < first[0], "the high pass kept running");
        l.set_timbre_filter_table(Some(synthetic()));
        assert_eq!(l.process_timbre(1.0, 1.0, 1.0 / 48_000.0), first);
    }

    #[test]
    fn a_timbre_change_drops_the_program_rocker_value() {
        let mut l = layer(CLAV_CLASS, PianoTimbre::Bright);
        l.timbre_rocker = Some(6);
        l.set_timbre(PianoTimbre::Bright);
        assert_eq!(l.timbre_filter_mode(), Some(0xC), "no change, value kept");
        l.set_timbre(PianoTimbre::Soft);
        assert_eq!(l.timbre_filter_mode(), Some(1));
        l.set_timbre(PianoTimbre::Bright);
        assert_eq!(l.timbre_filter_mode(), Some(0x5));
        assert_eq!(l.timbre_rocker, Some(3), "what an export writes");
    }

    #[test]
    fn the_stored_rocker_value_selects_the_row() {
        let mut l = layer(CLAV_CLASS, PianoTimbre::Bright);
        assert_eq!(l.timbre_filter_mode(), Some(0x5));
        l.timbre_rocker = Some(6);
        assert_eq!(l.timbre_filter_mode(), Some(0xC));
        assert_eq!(l.process_timbre(0.8, -0.4, 1.0 / 48_000.0), [0.4, -0.2]);
        l.timbre = PianoTimbre::Soft;
        assert_eq!(
            l.timbre_filter_mode(),
            Some(1),
            "a stale value gives way to the timbre"
        );
    }

    #[test]
    fn a_new_rocker_value_clears_the_filter_state() {
        let mut l = layer(CLAV_CLASS, PianoTimbre::Soft);
        let first = l.process_timbre(1.0, 1.0, 1.0 / 48_000.0);
        let second = l.process_timbre(1.0, 1.0, 1.0 / 48_000.0);
        assert!(second[0] < first[0], "high pass: {first:?} {second:?}");
        l.timbre = PianoTimbre::Off;
        assert_eq!(l.process_timbre(0.5, 0.5, 1.0 / 48_000.0), [0.5, 0.5]);
        l.timbre = PianoTimbre::Soft;
        assert_eq!(l.process_timbre(1.0, 1.0, 1.0 / 48_000.0), first);
    }

    /// `|H|` of a section at `w` radians per sample.
    fn magnitude(s: Biquad, w: f64) -> f64 {
        let at = |c0: f32, c1: f32, c2: f32| {
            let re = f64::from(c0) + f64::from(c1) * w.cos() + f64::from(c2) * (2.0 * w).cos();
            let im = -f64::from(c1) * w.sin() - f64::from(c2) * (2.0 * w).sin();
            re.hypot(im)
        };
        at(s.b0, s.b1, s.b2) / at(1.0, -s.a1, -s.a2)
    }

    #[test]
    fn retuning_is_the_identity_at_the_firmware_rate_and_keeps_the_end_gains() {
        let words = [0.6, -1.0, 1.85, 0.41, -0.86];
        let same = Biquad::retuned(words, 0.0);
        assert_eq!([same.b0, same.b1, same.a1, same.b2, same.a2], words);
        let r = 48_000.0 / FIRMWARE_FRAME_RATE_HZ;
        let moved = Biquad::retuned(words, (1.0 - r) / (1.0 + r));
        for w in [0.0, std::f64::consts::PI] {
            let (a, b) = (magnitude(same, w), magnitude(moved, w));
            assert!((a - b).abs() < 1e-3 * a.max(1.0), "w {w}: {a} {b}");
        }
        // the bilinear map sends 1 kHz of the firmware rate to the matching host frequency
        let w_fw = std::f64::consts::TAU * 1000.0 / FIRMWARE_FRAME_RATE_HZ;
        let w_host = 2.0 * ((w_fw / 2.0).tan() / r).atan();
        let (a, b) = (magnitude(same, w_fw), magnitude(moved, w_host));
        assert!((a - b).abs() < 1e-4 * a, "{a} {b}");
    }

    #[test]
    fn unknown_images_are_rejected() {
        for code in [vec![0u8; 16], vec![0u8; OFFSETS[1] + BYTES]] {
            let err = TimbreFilterTable::from_code(&code).unwrap_err();
            assert!(err.contains("not found"), "{err}");
        }
    }

    /// Runs only with an OS update file (`NS4_WAVE_TABLES`, local, never committed).
    #[test]
    fn the_os_table_has_the_recorded_response() {
        let Ok(file) = std::env::var(WAVE_TABLES_ENV) else {
            eprintln!("NS4_WAVE_TABLES unset: skipping a test that needs the OS update file");
            return;
        };
        let table = load(Some(&file)).unwrap().unwrap();
        let csv = include_str!("../../../../docs/research/data/piano-timbre-filter-response.csv");
        let mut lines = csv.lines().filter(|l| !l.starts_with('#'));
        let freqs: Vec<f64> = lines
            .next()
            .unwrap()
            .split(',')
            .skip(1)
            .map(|f| f.parse().unwrap())
            .collect();
        let mut rows = 0;
        for line in lines {
            let fields: Vec<&str> = line.split(',').collect();
            let mode: usize = fields[0].parse().unwrap();
            for (f, want) in freqs.iter().zip(&fields[1..]) {
                let w = std::f64::consts::TAU * f / FIRMWARE_FRAME_RATE_HZ;
                let h: f64 = table.rows[mode]
                    .iter()
                    .map(|&words| magnitude(Biquad::retuned(words, 0.0), w))
                    .product();
                let (db, want) = (20.0 * h.log10(), want.parse::<f64>().unwrap());
                assert!(
                    (db - want).abs() < 0.02,
                    "mode {mode:#x} at {f} Hz: {db} != {want}"
                );
            }
            rows += 1;
        }
        assert_eq!(rows, CLAV_MODES.len() + MODES - 0x10);
    }
}

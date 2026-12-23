//! Clav rockers (`Edt_Pno_kEq` on a class 4 sound) as the firmware plays them: an eleven biquad
//! cascade on the layer's stereo sum, opt-in (`--firmware-piano-timbre`, D22).
//!
//! Evidence: `docs/research/piano-timbre-gain.md` section 7, spec `docs/specs/piano-engine.md`.
//! The ARM routine `0xC00B29E8` sends one 55 word row of a ROM table (at `0xC02AE850`, v1.66) to
//! the sample DSP, twice per layer (left, right), and clears the filter state. The DSP's filter
//! descriptors run twelve biquads of seven words (five coefficients, two states) from the layer
//! mix to the layer output; the first is unity for the captured modes.
//!
//! | Fact | Tag |
//! |---|---|
//! | The sent words equal the ROM row of the mode, both copies (modes `0, 1, 4, 5, 8, 9, 0xC, 0xF`, four layers) | VERIFIED (`tools/arm_piano_timbre.py filter`, ARM run, v1.66) |
//! | Word order `b0, b1, a1, b2, a2`, `y = b0 x + b1 x1 + b2 x2 + a1 y1 + a2 y2` | VERIFIED by elimination: the only placement of the feedback words that is stable for all 96 non-unity sections of modes `0..=0x1A` |
//! | The cascade runs on the layer mix in the IIR accelerator | ASSUMED: read from the DSP data image (descriptors, buffer pointers); the LLE does not model the accelerator |
//! | The sample DSP runs at [`FIRMWARE_FRAME_RATE_HZ`] | ASSUMED (measured for the other DSP images) |
//!
//! The table is read at setup time from the user's own OS update file (`NS4_WAVE_TABLES`, D128);
//! nothing of it is stored here. Without the file the engine keeps its timbre contour (D22).

use std::path::Path;
use std::sync::Arc;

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

const SECTIONS: usize = 11;
const WORDS: usize = 5;
/// VERIFIED: 55 words per mode (`tools/arm_piano_timbre.py filter`).
const ROW_BYTES: usize = SECTIONS * WORDS * 4;
/// Rows of the modes `0..=0xF`.
const BYTES: usize = 16 * ROW_BYTES;
/// `bank0_CODE` byte offsets of the table for OS v1.66 and v1.68.
///
/// VERIFIED: located in both images, content identical (fingerprint below).
const OFFSETS: [usize; 2] = [0x2A_E850, 0x2A_EBB8];
/// FNV-1a 64 of the sixteen rows (a check value, not firmware content).
const TABLE_FNV: u64 = 0xa2de_0268_2c07_55d2;

/// Firmware words of one biquad section, `b0, b1, a1, b2, a2`.
type Words = [f32; WORDS];

/// The rows of the eight Clav modes, indexed by the `kEq` value.
pub struct ClavTable {
    rows: [[Words; SECTIONS]; 8],
}

// no derive: a debug dump must not print firmware table words
impl std::fmt::Debug for ClavTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ClavTable")
    }
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

impl ClavTable {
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
            let rows = std::array::from_fn(|raw| {
                let row = usize::from(CLAV_MODES[raw]) * ROW_BYTES;
                std::array::from_fn(|s| std::array::from_fn(|w| word(row + 4 * (WORDS * s + w))))
            });
            return Ok(Self { rows });
        }
        Err("Clav filter table not found (OS v1.66 and v1.68 are known)".into())
    }

    fn from_file(path: &Path) -> Result<Self, String> {
        Self::from_code(&dsp_image::bank0_code(path)?)
    }
}

static CACHE: ImageCache<ClavTable> = ImageCache::new();

/// The table of the file `value` names (the `NS4_WAVE_TABLES` text), read once per file; `Ok(None)`
/// when no file is named. Setup time only: it can read the file and takes a lock.
pub fn load(value: Option<&str>) -> Result<Option<Arc<ClavTable>>, String> {
    CACHE.get(value, ClavTable::from_file)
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
    engine.piano_a.set_clav_table(Some(table.clone()));
    engine.piano_b.set_clav_table(Some(table));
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
pub(super) struct ClavFilter {
    table: Option<Arc<ClavTable>>,
    /// `(kEq value, sample rate bits)` the sections were built for.
    built_for: Option<(u8, u32)>,
    sections: [Biquad; SECTIONS],
    /// Number of non-unity sections kept at the front of `sections`.
    used: usize,
    state: [[[f32; 2]; SECTIONS]; 2],
}

impl ClavFilter {
    pub(super) fn set_table(&mut self, table: Option<Arc<ClavTable>>) {
        // the same table again (options re-sent during a held note) keeps the states
        if matches!((&self.table, &table), (Some(a), Some(b)) if Arc::ptr_eq(a, b)) {
            return;
        }
        self.table = table;
        self.built_for = None;
    }

    fn build(&mut self, raw: u8, sample_rate: f32) {
        let Some(table) = &self.table else {
            return;
        };
        let r = f64::from(sample_rate) / FIRMWARE_FRAME_RATE_HZ;
        let k = (1.0 - r) / (1.0 + r);
        self.used = 0;
        for words in table.rows[usize::from(raw & 7)] {
            if words != [1.0, 0.0, 0.0, 0.0, 0.0] {
                self.sections[self.used] = Biquad::retuned(words, k);
                self.used += 1;
            }
        }
        // the firmware clears the states with every new row
        self.state = [[[0.0; 2]; SECTIONS]; 2];
        self.built_for = Some((raw, sample_rate.to_bits()));
    }

    pub(super) fn process(&mut self, raw: u8, sample_rate: f32, x: [f32; 2]) -> [f32; 2] {
        if self.built_for != Some((raw, sample_rate.to_bits())) {
            self.build(raw, sample_rate);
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
    /// generic modes and, when a table is installed ([`attach`]), the Clav rocker filter. Reads
    /// nothing, so a host may call it on the audio thread.
    pub fn set_firmware_piano_timbre(&mut self, on: bool) {
        if on != self.firmware_timbre_gain {
            self.firmware_timbre_gain = on;
            // the states of the last time it ran are stale
            self.clav_filter.built_for = None;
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

    /// The installed filter table.
    pub(crate) fn clav_table(&self) -> Option<Arc<ClavTable>> {
        self.clav_filter.table.clone()
    }

    /// Installs a Clav filter table (`None` removes it).
    pub fn set_clav_table(&mut self, table: Option<Arc<ClavTable>>) {
        self.clav_filter.set_table(table);
    }

    /// The `kEq` value whose Clav filter plays on this layer, `None` when the engine contour or
    /// the gain tables apply.
    pub(super) fn clav_rockers(&self) -> Option<u8> {
        if !self.firmware_timbre_gain || self.clav_filter.table.is_none() {
            return None;
        }
        let class = self
            .sound
            .as_ref()
            .and_then(|sound| sound.firmware_level.as_ref())
            .map(|model| model.class());
        (class == Some(CLAV_CLASS)).then(|| timbre_bits(self.timbre, self.timbre_rocker) as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::piano::npno_level::{test_image, NpnoLevel};
    use crate::piano::NpnoSound;
    use crate::render_opts_wave::WAVE_TABLES_ENV;

    const UNITY: Words = [1.0, 0.0, 0.0, 0.0, 0.0];

    /// `kEq` 1: first order high pass; `kEq` 6: half gain; the others unity.
    fn synthetic() -> Arc<ClavTable> {
        let mut rows = [[UNITY; SECTIONS]; 8];
        rows[1][0] = [1.0, -1.0, 0.9, 0.0, 0.0];
        rows[6][2] = [0.5, 0.0, 0.0, 0.0, 0.0];
        Arc::new(ClavTable { rows })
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
        layer.set_clav_table(Some(synthetic()));
        layer
    }

    #[test]
    fn the_filter_needs_the_opt_in_a_class_4_sound_and_a_table() {
        let mut l = layer(CLAV_CLASS, PianoTimbre::Soft);
        assert_eq!(l.clav_rockers(), Some(1));
        l.firmware_timbre_gain = false;
        assert_eq!(l.clav_rockers(), None, "default off");
        l.firmware_timbre_gain = true;
        l.set_clav_table(None);
        assert_eq!(
            l.clav_rockers(),
            None,
            "no OS file keeps the engine contour"
        );
        assert_eq!(layer(5, PianoTimbre::Soft).clav_rockers(), None);
    }

    #[test]
    fn switching_reads_nothing_and_keeps_the_installed_table() {
        let mut l = layer(CLAV_CLASS, PianoTimbre::Soft);
        let first = l.process_timbre(1.0, 1.0, 1.0 / 48_000.0);
        l.process_timbre(1.0, 1.0, 1.0 / 48_000.0);
        l.set_firmware_piano_timbre(false);
        assert_eq!(l.clav_rockers(), None);
        l.set_firmware_piano_timbre(true);
        assert_eq!(l.clav_rockers(), Some(1), "the table stayed");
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
        assert!(e.piano_a.clav_filter.table.is_none());
        e.reserve_audio_stages();
        let o = crate::render_opts::FirmwareOptions {
            piano_timbre_gain: true,
            ..Default::default()
        };
        o.apply_exact(&mut e);
        for piano in [&e.piano_a, &e.piano_b] {
            assert!(piano.firmware_timbre_gain);
            assert!(piano.clav_filter.table.is_some());
        }
    }

    #[test]
    fn layer_init_keeps_the_installed_table() {
        let mut e = Stage4Engine::new(48_000.0);
        e.piano_a.set_clav_table(Some(synthetic()));
        let table = e.piano_a.clav_table().unwrap();
        e.layer_init(crate::engine::LayerInitTarget::All);
        assert!(Arc::ptr_eq(&e.piano_a.clav_table().unwrap(), &table));
        assert!(e.piano_b.clav_table().is_none());
    }

    #[test]
    fn no_named_file_installs_nothing() {
        let mut e = Stage4Engine::new(48_000.0);
        attach(&mut e, None);
        apply(&mut e, true, Some("  "));
        assert!(e.piano_a.clav_filter.table.is_none());
    }

    #[test]
    fn the_same_table_again_keeps_the_filter_state() {
        let mut l = layer(CLAV_CLASS, PianoTimbre::Soft);
        let table = l.clav_filter.table.clone();
        let first = l.process_timbre(1.0, 1.0, 1.0 / 48_000.0);
        l.set_clav_table(table);
        l.set_firmware_piano_timbre(true);
        let second = l.process_timbre(1.0, 1.0, 1.0 / 48_000.0);
        assert!(second[0] < first[0], "the high pass kept running");
        l.set_clav_table(Some(synthetic()));
        assert_eq!(l.process_timbre(1.0, 1.0, 1.0 / 48_000.0), first);
    }

    #[test]
    fn a_timbre_change_drops_the_program_rocker_value() {
        let mut l = layer(CLAV_CLASS, PianoTimbre::Bright);
        l.timbre_rocker = Some(6);
        l.set_timbre(PianoTimbre::Bright);
        assert_eq!(l.clav_rockers(), Some(6), "no change, value kept");
        l.set_timbre(PianoTimbre::Soft);
        assert_eq!(l.clav_rockers(), Some(1));
        l.set_timbre(PianoTimbre::Bright);
        assert_eq!(l.clav_rockers(), Some(3));
        assert_eq!(l.timbre_rocker, Some(3), "what an export writes");
    }

    #[test]
    fn the_stored_rocker_value_selects_the_row() {
        let mut l = layer(CLAV_CLASS, PianoTimbre::Bright);
        assert_eq!(l.clav_rockers(), Some(3));
        l.timbre_rocker = Some(6);
        assert_eq!(l.clav_rockers(), Some(6));
        assert_eq!(l.process_timbre(0.8, -0.4, 1.0 / 48_000.0), [0.4, -0.2]);
        l.timbre = PianoTimbre::Soft;
        assert_eq!(
            l.clav_rockers(),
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
            let err = ClavTable::from_code(&code).unwrap_err();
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
        let csv = include_str!("../../../../docs/research/data/clav-filter-response.csv");
        let mut lines = csv.lines().filter(|l| !l.starts_with('#'));
        let freqs: Vec<f64> = lines
            .next()
            .unwrap()
            .split(',')
            .skip(2)
            .map(|f| f.parse().unwrap())
            .collect();
        let mut rows = 0;
        for line in lines {
            let fields: Vec<&str> = line.split(',').collect();
            let raw: usize = fields[0].parse().unwrap();
            assert_eq!(fields[1].parse::<u8>().unwrap(), CLAV_MODES[raw]);
            for (f, want) in freqs.iter().zip(&fields[2..]) {
                let w = std::f64::consts::TAU * f / FIRMWARE_FRAME_RATE_HZ;
                let h: f64 = table.rows[raw]
                    .iter()
                    .map(|&words| magnitude(Biquad::retuned(words, 0.0), w))
                    .product();
                let (db, want) = (20.0 * h.log10(), want.parse::<f64>().unwrap());
                assert!(
                    (db - want).abs() < 0.02,
                    "kEq {raw} at {f} Hz: {db} != {want}"
                );
            }
            rows += 1;
        }
        assert_eq!(rows, 8);
    }
}

//! The oscillator table of `--synth-p lle`: the level of each ANALOG wave as the firmware emulation
//! plays it, and no per-wave or per-type factor on the displayed cutoff.
//!
//! The fitted table ([`PTable::FITTED`]) carries one gain and one cutoff factor per row. Against
//! full-sound LLE renders of one program per wave, its saw and square rows match, its MULTI row is
//! 4.5 to 8.3 dB too loud and the unfitted rows (sine, triangle, SUB OSC, SYNC) are about 8 dB too
//! loud (`docs/research/synth-osc-level-lle.md`). This table keeps the saw level as the anchor and takes
//! every other level from the ARM's `P[16]` word of the wave.

use super::p_stage_words::StageWords;
use super::p_table::{PTableSpec, PWAVE_COUNT};
use super::p_words::{words_for, GAIN_PER_P16};
use super::{PTable, PWave};

/// Row gain of an ANALOG `(category, wave)` pair under `--synth-p lle`; `None` when the ARM words
/// hold no type for the pair.
///
/// VERIFIED (ratios against the pure saw): `GAIN_PER_P16 * P[16]` of the wave's type
/// (`docs/research/data/synth-p-words.csv`; square 0.7, pulse 33 0.8, pulse 10 1.0 of the saw),
/// and `GAIN_PER_P16` for the MULTI and SUPER stages, which apply their own `P[16]`. LLE, filter
/// off, one note: within 0.4 dB for PURE, SUB OSC, SYNC 2 to 9, SHAPE triangle and saw, SHAPE
/// SINE and SUPER wave 0; MULTI within 3.0 dB; SHAPE square 1.5 dB; SYNC sine and SUPER wave 1
/// 3.2 dB (`docs/research/synth-osc-level-lle.md` s2). `GAIN_PER_P16` itself is the EMPIRICAL saw
/// anchor.
pub fn lle_level(category: u8, wave: u8) -> Option<f32> {
    if StageWords::for_wave(category, wave).is_some() {
        return Some(GAIN_PER_P16);
    }
    words_for(category, wave).map(|w| w.engine_gain())
}

impl PTableSpec {
    /// The table of `--synth-p lle`: the rows of [`PTableSpec::verified`] with every cutoff factor
    /// at 1.0, and [`PTable::lle`] set.
    ///
    /// VERIFIED (LLE, saw, resonance 0): with a factor of 1.0 and no type factor the level a filter
    /// removes is within 0.1 dB of the emulator on LP12 and LP24 at 500 and 2000 Hz, within 1.1 dB
    /// on Ladder24, 1.3 dB on band pass and 1.5 dB on high pass
    /// (`docs/research/synth-osc-level-lle.md` s3).
    pub fn lle() -> PTableSpec {
        let base = PTableSpec::verified().table();
        let milli = |x: f32| (x * 1000.0).round() as i32;
        let mut rows = [None; PWAVE_COUNT];
        for w in PWave::ALL {
            let b = base.block(w);
            rows[w as usize] = Some([
                milli(b.gain),
                milli(b.weight2),
                milli(b.ratio2),
                milli(b.shape),
                1000,
            ]);
        }
        PTableSpec::from_rows(rows, true).with_lle()
    }
}

impl super::SynthLayer {
    /// Whether the table takes the level and cutoff of the emulator (`--synth-p lle`).
    #[inline]
    pub(super) fn lle_table(&self) -> bool {
        self.p_table.is_some_and(|t: PTable| t.lle)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{FilterModel, FwStage, SynthChain, SynthLayer, VaWaveform};
    use super::*;

    /// RMS of one held note of a strip layer with `table` on the wave `(category, wave)`.
    fn rms(table: PTable, category: u8, wave: u8, filter: Option<f32>) -> f32 {
        let mut s = SynthLayer::new(48_000.0);
        s.chain = SynthChain::FirmwareStrip;
        s.filter_on = filter.is_some();
        s.filter_model = FilterModel::Lp24;
        s.cutoff_hz = filter.unwrap_or(s.cutoff_hz);
        s.resonance = 0.0;
        s.waveform = VaWaveform::Saw;
        s.p_table = Some(table);
        s.p_wave = PWave::from_category_wave(category, wave);
        s.lle_level = lle_level(category, wave);
        s.stage_words = StageWords::for_wave(category, wave);
        s.strip_stage = FwStage::from_category_wave(category, wave);
        s.strip_stages = s.strip_stage.is_some();
        s.note_on(60, 127);
        let mut acc = 0.0f64;
        for i in 0..24_000 {
            let [l, _] = s.render_frame();
            if i >= 12_000 {
                acc += f64::from(l * l);
            }
        }
        (acc / 12_000.0).sqrt() as f32
    }

    #[test]
    fn levels_follow_the_arm_words() {
        let close = |c, w, want: f32| {
            let got = lle_level(c, w).unwrap();
            assert!((got - want).abs() < 1e-6, "({c}, {w}) {got} vs {want}");
        };
        close(0, 2, 0.4);
        close(0, 3, 0.28);
        close(0, 4, 0.32);
        close(0, 5, 0.4);
        close(2, 3, 0.28);
        close(2, 6, 0.4);
        close(5, 1, GAIN_PER_P16);
        close(6, 0, GAIN_PER_P16);
        assert_eq!(lle_level(9, 0), None);
    }

    #[test]
    fn the_table_has_no_cutoff_factor_and_keeps_the_saw_anchor() {
        let t = PTableSpec::lle().table();
        assert!(t.lle && t.words);
        assert!(PWave::ALL.iter().all(|&w| t.block(w).cutoff_scale == 1.0));
        assert!((t.block(PWave::PureSaw).gain - 0.4).abs() < 1e-6);
        let fitted = PTable::FITTED;
        assert!(!fitted.lle);
    }

    #[test]
    fn an_unfitted_wave_drops_to_the_saw_level() {
        // SYNC chop saw 1: the fitted table leaves it at the idle 1.0.
        let fitted = rms(PTable::FITTED, 2, 6, None);
        let lle = rms(PTableSpec::lle().table(), 2, 6, None);
        assert!(fitted > 1e-4, "{fitted}");
        assert!((lle / fitted - 0.4).abs() < 0.01, "{lle} vs {fitted}");
    }

    #[test]
    fn multi_drops_from_the_fitted_row_to_the_stage_level() {
        let fitted = rms(PTable::FITTED, 5, 1, None);
        let lle = rms(PTableSpec::lle().table(), 5, 1, None);
        assert!(fitted > 1e-4, "{fitted}");
        assert!(
            (lle / fitted - GAIN_PER_P16 / 3.8).abs() < 0.02,
            "{lle} vs {fitted}"
        );
    }

    #[test]
    fn the_filter_gets_the_displayed_cutoff() {
        // FITTED multiplies the MULTI cutoff by 2.0, `lle` by nothing: less comes through.
        let t = PTableSpec::lle().table();
        let open = rms(t, 5, 1, None);
        let shut = rms(t, 5, 1, Some(500.0));
        let fitted_ratio = rms(PTable::FITTED, 5, 1, Some(500.0)) / rms(PTable::FITTED, 5, 1, None);
        assert!(
            shut / open < 0.9 * fitted_ratio,
            "{} vs {fitted_ratio}",
            shut / open
        );
    }

    #[test]
    fn the_option_parses_and_a_preset_sets_the_level() {
        use super::super::{PSpec, SynthOscMode};
        assert_eq!(PSpec::parse("lle"), Ok(PSpec::Lle));
        assert_eq!(PSpec::Lle.table(), Some(PTableSpec::lle().table()));
        let mut s = SynthLayer::new(48_000.0);
        let mut morph = crate::morph::MorphParameter::new(0.0);
        let mut dec = crate::cbin::synth_preset::SynthLayerDecoded {
            osc_mode: SynthOscMode::Analog,
            osc_category: 0,
            osc_wave: 3,
            ..Default::default()
        };
        crate::synth_params::apply_decoded_layer(&mut s, &mut morph, &dec);
        assert_eq!(s.lle_level, lle_level(0, 3));
        dec.osc_mode = SynthOscMode::Fm;
        crate::synth_params::apply_decoded_layer(&mut s, &mut morph, &dec);
        assert_eq!(s.lle_level, None, "only the ANALOG waves were measured");
    }
}

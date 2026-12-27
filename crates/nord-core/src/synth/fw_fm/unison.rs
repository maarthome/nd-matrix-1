//! Unison of the firmware FM stage: the ARM rewrites three inputs of the stage, nothing else.
//!
//! VERIFIED (ARM run, `docs/research/synth-fm-unison.md`): per Unison setting the voice record
//! takes the detune ratios `P[-32..-29]`, the pan weights `P[-16..-9]` and the level `P[16]`.
//! The ratios are the WAVE stage's words ([`WaveWords`], captured from the LLE). At Unison 0 the
//! words are those of the strip type, so nothing is changed. Compared with the LLE voice record in
//! `docs/research/fm-wave-lle-compare.md`.
//!
//! The word values are checked against the committed LLE capture of the same writer by
//! `the_words_equal_the_lle_capture_of_every_wave_layer` and
//! `the_pan_and_level_words_are_the_captured_wave_words`.

use super::FmInputs;
use crate::synth::fw_wave_words::WaveWords;

/// VERIFIED: the rotation `cos(pi / 8)`, `sin(pi / 8)` of the pan words `0xC168A..0xC1691`, checked by
/// `the_pan_and_level_words_are_the_captured_wave_words`.
const COS: f32 = 0.923_879_5;
const SIN: f32 = 0.382_683_43;
/// VERIFIED: `P[-16..-9]` of Unison 1 (one group) and of Unison 2 and 3 (two groups), checked by
/// `the_pan_and_level_words_are_the_captured_wave_words`.
const PAIR: [f32; 8] = [COS, COS, SIN, SIN, 0.0, 0.0, 0.0, 0.0];
const QUAD: [f32; 8] = [COS, COS, SIN, SIN, COS, COS, SIN, SIN];
/// VERIFIED: `P[16]` of one voice, against which the captured Unison levels scale, checked by
/// `the_pan_and_level_words_are_the_captured_wave_words`.
const ONE_VOICE_LEVEL: f32 = 0.25;

impl FmInputs {
    /// These inputs with the words of the layer's Unison setting (`0..=3`, larger values clamp).
    pub fn with_unison(mut self, unison: u8) -> Self {
        if unison == 0 {
            return self;
        }
        let words = WaveWords::for_unison(unison);
        self.ratio = words.ratios;
        self.weights = if unison == 1 { PAIR } else { QUAD };
        let level = words.gain / ONE_VOICE_LEVEL;
        self.gain = [self.gain[0] * level, self.gain[1] * level];
        self
    }
}

#[cfg(test)]
mod tests {
    use super::super::voice::inputs_for;
    use super::super::{FmProgram, FmVoiceStream};
    use super::*;

    fn inputs_for_type(ty: u8) -> FmInputs {
        inputs_for(ty).expect("captured type")
    }

    fn stereo(unison: u8) -> Vec<(f32, f32)> {
        let p = FmProgram::select(1, 0, 2).expect("FM-H 2");
        let mut s = FmVoiceStream::new(p.ty);
        let inp = p.inputs_at(60.0, 0.2).with_unison(unison);
        (0..4_000)
            .map(|_| s.next_sample(&inp, &p.table, 48_000.0))
            .collect()
    }

    #[test]
    fn unison_zero_changes_nothing() {
        let inp = inputs_for_type(49);
        assert_eq!(inp.with_unison(0), inp);
    }

    #[test]
    fn the_words_are_the_arm_capture() {
        let one = inputs_for_type(49);
        let cents = |r: f32| 1200.0 * r.log2();
        for (unison, want) in [(1, [2.0, -2.0, 0.0, 0.0]), (2, [4.0, -4.0, -1.32, 1.33])] {
            let v = one.with_unison(unison);
            for (r, c) in v.ratio.iter().flatten().zip(want) {
                assert!(
                    (cents(*r) - c).abs() < 0.02,
                    "unison {unison}: {}",
                    cents(*r)
                );
            }
        }
        assert_eq!(one.with_unison(1).weights, PAIR);
        assert_eq!(one.with_unison(1).gain, one.gain);
        let four = one.with_unison(3);
        assert_eq!(four.weights, QUAD);
        assert!((four.gain[0] / one.gain[0] - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-5);
        assert_eq!(one.with_unison(9), four);
    }

    #[test]
    fn unison_makes_the_two_channels_differ_and_beat() {
        assert!(stereo(0).iter().all(|(l, r)| l == r), "one voice is mono");
        for unison in 1..=3 {
            let x = stereo(unison);
            assert!(
                x.iter().any(|(l, r)| (l - r).abs() > 1e-3),
                "unison {unison}"
            );
        }
    }

    /// `P[-16..-9]` is `own, own_y, cross_y, cross` of each oscillator (`fw_wave_words.rs`, whose
    /// words are the LLE capture); `P[16]` is the gain.
    #[test]
    fn the_pan_and_level_words_are_the_captured_wave_words() {
        let block = |u: u8| {
            let w = WaveWords::for_unison(u);
            let group = |j: usize| [w.own[j], w.own_y[j], w.cross_y[j], w.cross[j]];
            let mut out = [0.0f32; 8];
            out[..4].copy_from_slice(&group(0));
            out[4..].copy_from_slice(&group(1));
            out.map(f32::to_bits)
        };
        assert_eq!(block(1), PAIR.map(f32::to_bits));
        assert_eq!(block(2), QUAD.map(f32::to_bits));
        assert_eq!(block(3), QUAD.map(f32::to_bits));
        assert_eq!(
            WaveWords::for_unison(0).gain.to_bits(),
            ONE_VOICE_LEVEL.to_bits()
        );
    }
}

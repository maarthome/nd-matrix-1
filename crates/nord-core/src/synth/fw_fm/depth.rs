//! The modulation depth `x = DM(I2-5)` of the firmware FM stage: Osc Ctrl plus the oscillator
//! envelope.
//!
//! VERIFIED (LLE, `pno2:0xC1F91`, `docs/research/fm-wave-lle-compare.md` s3): `Osc Ctrl = knob /
//! 10`, the envelope adds `amount * level` for a positive amount and `|amount| * (1 - level)` for
//! a negative one, the sum is clipped to `0..=1`, and with Osc Env velocity the level is scaled by
//! `g / 128` of the ARM key byte.

use crate::synth::fw_velocity::key_byte;

/// The depth of one sample. `osc_ctrl` is the layer's Osc Ctrl in `0..=1` (its LFO term included
/// by the caller), `amount` the Osc Env Amount `-1..=1`, `level` the envelope `0..=1`, `velocity`
/// the note velocity `0..=1` when Osc Env velocity is on.
pub fn depth(osc_ctrl: f32, amount: f32, level: f32, velocity: Option<f32>) -> f32 {
    let level = level.clamp(0.0, 1.0) * velocity.map_or(1.0, |v| f32::from(key_byte(v)) / 128.0);
    let envelope = if amount >= 0.0 {
        amount * level
    } else {
        -amount * (1.0 - level)
    };
    let x = osc_ctrl + envelope;
    if x.is_finite() {
        x.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The LLE readings of `pno2:0xC1F91`: `(knob, amount, level, velocity, x)`.
    #[test]
    fn the_law_reproduces_the_lle_readings() {
        let v100 = Some(100.0 / 127.0);
        for (ctrl, amount, level, velocity, x) in [
            (0.252, 0.0, 1.0, None, 0.252),
            (0.0, 0.5, 1.0, None, 0.5),
            (0.0, 1.0, 1.0, None, 1.0),
            (0.504, 0.5, 1.0, None, 1.0),
            (0.504, -0.5, 1.0, None, 0.504),
            (0.0, -1.0, 1.0, None, 0.0),
            (0.0, -0.5, 0.0, None, 0.5),
            (0.252, -0.5, 0.0, None, 0.752),
            (0.252, 0.5, 0.0, None, 0.252),
            (0.0, 1.0, 1.0, v100, 0.7656),
        ] {
            let got = depth(ctrl, amount, level, velocity);
            assert!((got - x).abs() < 2e-3, "{ctrl} {amount} {level}: {got}");
        }
    }

    #[test]
    fn it_stays_in_range_for_bad_input() {
        assert_eq!(depth(2.0, 1.0, 1.0, None), 1.0);
        assert_eq!(depth(f32::NAN, 0.0, 0.0, None), 0.0);
    }

    fn layer(amount: f32, unison: u8) -> Vec<[f32; 2]> {
        use crate::synth::{FmProgram, SynthLayer, SynthOscMode};
        let mut s = SynthLayer::new(48_000.0);
        s.osc_mode = SynthOscMode::Fm;
        s.filter_on = false;
        s.fw_fm_voice = true;
        s.fw_fm_program = FmProgram::select(1, 0, 2);
        s.fm_amount = 0.0;
        s.osc_env_amount = amount;
        s.osc_env_decay_sec = 45.0;
        s.unison = unison;
        s.note_on(60, 100);
        (0..4_800).map(|_| s.render_frame()).collect()
    }

    /// The engine path: with Osc Ctrl at 0, a positive Osc Env Amount held at level 1 modulates
    /// (`x = 1`) while a negative one does not (`x = 0`, `Chrome Layer`'s law).
    #[test]
    fn the_engine_reads_the_envelope_into_the_depth() {
        let rms_of_difference = |a: &[[f32; 2]], b: &[[f32; 2]]| {
            let d: f32 = a.iter().zip(b).map(|(x, y)| (x[0] - y[0]).powi(2)).sum();
            (d / a.len() as f32).sqrt()
        };
        // after the envelope attack
        let held = |amount: f32| layer(amount, 0).split_off(2_400);
        let off = held(0.0);
        assert!(rms_of_difference(&off, &held(1.0)) > 1e-2);
        assert!(rms_of_difference(&off, &held(-1.0)) < 1e-3);
    }

    /// The engine path: Unison reaches the firmware FM voice as a stereo spread.
    #[test]
    fn the_engine_plays_unison_in_stereo() {
        assert!(layer(0.5, 0).iter().all(|f| f[0] == f[1]));
        assert!(layer(0.5, 2).iter().any(|f| (f[0] - f[1]).abs() > 1e-4));
    }
}

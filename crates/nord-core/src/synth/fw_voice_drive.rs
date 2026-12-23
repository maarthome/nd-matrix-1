//! The per-voice Filter Drive stage after the filter (opt-in `--synth-filter-drive`,
//! `docs/research/synth-filter-drive.md`).
//!
//! The ARM writes a gain and an output level per Drive setting to words `0x2A..0x2D` of the voice
//! strip; PNO core 2 (pc `0x127CEE..`) multiplies the filtered sample by the gain, looks it up in a
//! saturator table and scales the result. The chip runs the stage at every setting, `0` included.
//! It oversamples around the table; this port applies the curve once per sample.

/// VERIFIED: `(gain, level)` for Drive `0..=3`, the f32 words `DM(0xE002A)` and `DM(0xE002C)` in
/// the ARM's messages of a full-machine run, one program with only the two Drive bits changed
/// (`docs/research/synth-filter-drive.md`), exact. ASSUMED: the second word scales the output.
const WORDS: [(f32, f32); 4] = [(0.9, 0.46), (1.5, 0.28), (2.5, 0.2), (4.0, 0.16)];

/// EMPIRICAL: `a tanh(b1 u + b2 u^2 + b3 u^3)` per side, least squares against the 129 sampled
/// words of the table at `DM(0xC06DF)` (the table itself is firmware data and is not copied), max
/// error 0.0025 of full scale.
const POSITIVE: [f32; 4] = [0.94429, 2.88665, -0.03979, 4.49264];
const NEGATIVE: [f32; 4] = [0.99794, 2.74623, -0.05261, 4.48248];

/// The table's curve for an input in `-1..=1` (clamped).
fn saturate(x: f32) -> f32 {
    let u = x.abs().min(1.0);
    let [a, b1, b2, b3] = if x < 0.0 { NEGATIVE } else { POSITIVE };
    (a * (u * (b1 + u * (b2 + u * b3))).tanh()).copysign(x)
}

/// The Drive stage for one sample `x` (chip units, the filter output) at the layer's
/// `filter_drive` (`0..=1`, four panel settings).
pub fn fw_voice_drive(x: f32, filter_drive: f32) -> f32 {
    let (gain, level) = WORDS[(filter_drive.clamp(0.0, 1.0) * 3.0).round() as usize];
    level * saturate(gain * x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_sampled_table_points() {
        for (x, want) in [(0.25, 0.620_769), (0.5, 0.910_439), (1.0, 0.945_113)] {
            assert!((saturate(x) - want).abs() < 0.0025, "{x}");
        }
        for (x, want) in [(-0.25, -0.635_285), (-0.5, -0.956_74), (-1.0, -0.998_524)] {
            assert!((saturate(x) - want).abs() < 0.0025, "{x}");
        }
        assert_eq!(saturate(0.0), 0.0);
        assert_eq!(saturate(9.0), saturate(1.0));
    }

    #[test]
    fn more_drive_compresses_a_loud_sample_and_lifts_a_quiet_one() {
        let quiet: Vec<f32> = [0.0, 0.34, 0.67, 1.0]
            .map(|d| fw_voice_drive(0.01, d))
            .to_vec();
        assert!(quiet.windows(2).all(|w| w[1] > w[0]), "{quiet:?}");
        let ratio = |d| fw_voice_drive(0.25, d) / fw_voice_drive(0.025, d);
        assert!(ratio(1.0) < ratio(0.0) * 0.6);
    }

    #[test]
    fn the_layer_drive_is_heard_only_with_the_switch() {
        use crate::synth::{SynthChain, SynthLayer};
        let render = |drive: f32, on: bool| {
            let mut s = SynthLayer::new(48_000.0);
            s.chain = SynthChain::FirmwareStrip;
            s.filter_drive = drive;
            s.fw_filter_drive = on;
            s.note_on(48, 100);
            (0..4_800).map(|_| s.render_frame()[0]).collect::<Vec<_>>()
        };
        assert_eq!(render(0.0, false), render(1.0, false));
        assert_ne!(render(0.0, true), render(1.0, true));
        assert!(render(1.0, true).iter().all(|v| v.is_finite()));
    }
}

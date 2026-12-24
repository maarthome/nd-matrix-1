//! The absolute scale of the delay's input, opt-in with `FirmwareFx::delay_bus_scale`
//! (`docs/research/fx-delay-bus-and-colour.md` s2).
//!
//! The engine's samples are DAC fractions. The firmware delay reads a bus that is still in front
//! of one word of its unit, the master word and the DAC doubling, so for the same output level its
//! input is `x * post / (2 * master * word)`, where `post` is the gain the engine applies after
//! the rack to what the firmware has in front of its delay: the layer fader on an organ unit, the
//! SMP bus word of `--firmware-piano-fx1` on a piano unit, nothing on a synth unit. The stage runs
//! in those units: the input is scaled up, the output scaled back. Only the level stage's floor and
//! cap, the Analog shaper and the packed line storage can tell the difference.

use super::fw_delay_analog::DelayUnit;
use super::LayerFxChain;
use crate::level_chain::{PIANO_POST_DELAY_WORD, SYNTH_POST_DELAY_WORD};
use crate::organ::output_level::ORGAN_SECOND_GAIN_WORD;
use crate::piano::downstream::FX_MASTER_GAIN_WORD;

/// Bounds of the scale. The lower one keeps an organ layer with its fader down (`post = 0`) from
/// dividing by zero; ASSUMED, the engine then drops echoes that the firmware would still play.
const SCALE_MIN: f32 = 1e-3;
const SCALE_MAX: f32 = 16.0;

impl DelayUnit {
    /// Gain from the delay's dry output to the DAC fraction: the word of the unit behind the
    /// delay, the master word `DM(0xB651A)` and the DAC doubling.
    ///
    /// VERIFIED (LLE, `tools/lle_fx_delay_scale.py`): doubling the word in front of the delay
    /// doubles the delay's own input meter, doubling the word behind it leaves the meter
    /// bit-identical and doubles the output. Synth `3.25` (rows 7..9), piano `2.5` (rows 5, 6),
    /// organ `1.3` (PNO core 1 `DM(0xB2FF0)`). The master word and the doubling are D39.
    fn bus_to_dac(self) -> f32 {
        let word = match self {
            Self::Synth => SYNTH_POST_DELAY_WORD,
            Self::Piano => PIANO_POST_DELAY_WORD,
            Self::Organ => ORGAN_SECOND_GAIN_WORD,
        };
        2.0 * f32::from_bits(FX_MASTER_GAIN_WORD) * word
    }
}

impl LayerFxChain {
    /// Firmware bus value of the delay input per unit of the engine sample that enters
    /// `process_delay`; `1.0` with the switch off.
    pub(super) fn delay_scale(&self) -> f32 {
        if !self.firmware_fx.delay_bus_scale {
            return 1.0;
        }
        // ASSUMED: the engine's DAC fraction is the hardware's for the same note. Where the
        // native voice level is off (`organ-fx1-bus.md` s5), the delay sees the same offset.
        (self.delay_post_gain / self.delay_unit.bus_to_dac()).clamp(SCALE_MIN, SCALE_MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FS: f32 = 48_000.0;

    fn chain(unit: DelayUnit, scaled: bool, line: bool) -> LayerFxChain {
        let mut c = LayerFxChain::new(FS);
        c.delay_unit = unit;
        c.firmware_fx.delay_bus_scale = scaled;
        c.firmware_fx.delay_line = line;
        c.delay_enabled = true;
        c.delay_feedback = 0.8;
        c.delay_mix = 0.5;
        c.delay_filter = super::super::DelayFilterMode::Lp;
        c.delay_time_ms = 20.0;
        c.snap_delay_time(120.0);
        c
    }

    /// A 600 frame burst of level `amp` through the delay.
    fn render(c: &mut LayerFxChain, amp: f32, frames: usize) -> Vec<f32> {
        (0..frames)
            .map(|n| {
                let x = if n < 600 {
                    amp * (n as f32 * 0.2).sin()
                } else {
                    0.0
                };
                c.process_delay(x, x, 120.0, 1.0 / FS)[0]
            })
            .collect()
    }

    #[test]
    fn the_scale_is_one_over_the_gain_behind_the_delay() {
        for (unit, want) in [
            (DelayUnit::Synth, 0.824_46),
            (DelayUnit::Piano, 1.071_80),
            (DelayUnit::Organ, 2.061_15),
        ] {
            let c = chain(unit, true, false);
            assert!((c.delay_scale() - want).abs() < 1e-4, "{}", c.delay_scale());
        }
        assert_eq!(chain(DelayUnit::Organ, false, false).delay_scale(), 1.0);
    }

    #[test]
    fn the_gain_behind_the_rack_moves_into_the_delay_input_and_is_bounded() {
        let mut c = chain(DelayUnit::Organ, true, false);
        c.delay_post_gain = 0.25;
        assert!((c.delay_scale() - 2.061_15 / 4.0).abs() < 1e-4);
        c.delay_post_gain = 0.0;
        assert_eq!(c.delay_scale(), SCALE_MIN);
        c.delay_post_gain = 1e6;
        assert_eq!(c.delay_scale(), SCALE_MAX);
    }

    #[test]
    fn a_linear_delay_does_not_hear_the_scale() {
        let a = render(&mut chain(DelayUnit::Organ, false, false), 0.3, 6_000);
        let b = render(&mut chain(DelayUnit::Organ, true, false), 0.3, 6_000);
        for (x, y) in a.iter().zip(&b) {
            assert!((x - y).abs() < 1e-6, "{x} {y}");
        }
    }

    #[test]
    fn the_level_stage_sees_the_scaled_signal() {
        // the same chain with the switch off, fed `k` times louder and scaled back
        let k = chain(DelayUnit::Organ, true, true).delay_scale();
        let got = render(&mut chain(DelayUnit::Organ, true, true), 0.004, 6_000);
        let plain = render(&mut chain(DelayUnit::Organ, false, true), 0.004, 6_000);
        let want: Vec<f32> = render(&mut chain(DelayUnit::Organ, false, true), 0.004 * k, 6_000)
            .iter()
            .map(|v| v / k)
            .collect();
        for (x, y) in got.iter().zip(&want) {
            assert!((x - y).abs() < 1e-7, "{x} {y}");
        }
        assert!(got.iter().zip(&plain).any(|(x, y)| (x - y).abs() > 1e-5));
    }
}

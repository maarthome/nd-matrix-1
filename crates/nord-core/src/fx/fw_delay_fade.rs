//! The firmware's cross-fade on a delay time change in Digital mode, on the organ units
//! (`FirmwareFx::delay_time_fade`, `docs/research/fx-delay-fade.md`).
//!
//! The organ delay (`0x1208D9`, PNO core 1) holds two read taps and a weight `x`: the ARM writes the
//! old time, `-32768` (weight to zero), the new time and a step of `30.199`, and the routine moves
//! `x` by the truncated step once a call:
//! `x <- min(x + 30, 32768)`, `out = new x / 32768 + old (1 - x / 32768)`.
//! The engine without it jumps to the new tap at once.
//!
//! ASSUMED: when the time moves again during a fade, the new time waits for the fade to end (the
//! ARM rate limits its writes; the period is not measured). The piano and synth units get their time
//! through another ARM path with no words to the FX core, so this stage leaves them alone.

use super::fw_delay_analog::DelayUnit;

/// VERIFIED: the weight step of one call, `trunc(30.199293)`; the weight goes `30, 60, ..` and
/// saturates at `32768` on call 1093 (`sharc-fx` run of `0x1208D9`, `fx-delay-fade.md` s2).
const STEP: u64 = 30;
/// VERIFIED: full scale of the weight.
const FULL: u64 = 32_768;
/// VERIFIED: a delay unit makes one call a DSP pass of two frames (`fx-unit-rates.md`).
const CALLS_PER_SECOND: f64 = crate::organ::FIRMWARE_FRAME_RATE_HZ / 2.0;

/// The two taps of one chain and the progress of the fade between them.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct FwDelayFade {
    new: f32,
    old: f32,
    /// Calls since the fade began, fractional at the host rate.
    calls: f64,
    primed: bool,
}

/// What to read this frame: `new` weighted by `weight`, `old` by the rest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Taps {
    pub new: f32,
    pub old: f32,
    pub weight: f32,
}

impl FwDelayFade {
    /// Forgets the taps: the next frame starts on its target with no fade (program load, delay off).
    pub(super) fn park(&mut self) {
        self.primed = false;
    }

    fn weight(&self) -> f32 {
        let x = (self.calls.floor() as u64).saturating_mul(STEP).min(FULL);
        x as f32 / FULL as f32
    }

    /// Advances one host frame towards `target` (in samples of the delay line).
    pub(super) fn advance(&mut self, target: f32, sample_rate: f32) -> Taps {
        if !self.primed {
            *self = Self {
                new: target,
                old: target,
                calls: FULL as f64,
                primed: true,
            };
        } else if target != self.new && self.weight() >= 1.0 {
            self.old = self.new;
            self.new = target;
            self.calls = 0.0;
        } else {
            self.calls += CALLS_PER_SECOND / f64::from(sample_rate.max(1.0));
        }
        Taps {
            new: self.new,
            old: self.old,
            weight: self.weight(),
        }
    }

    /// Whether the stage runs: only the organ units cross-fade on the FX words.
    pub(super) fn applies(unit: DelayUnit) -> bool {
        unit == DelayUnit::Organ
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::LayerFxChain;

    const FS: f32 = 48_000.0;

    #[test]
    fn a_new_time_starts_on_the_old_tap_and_reaches_the_new_one_after_1093_calls() {
        let mut f = FwDelayFade::default();
        assert_eq!(f.advance(100.0, FS).weight, 1.0, "first frame: no fade");
        let t = f.advance(200.0, FS);
        assert_eq!((t.new, t.old, t.weight), (200.0, 100.0, 0.0));
        // host frames per call of the unit
        let per_call = f64::from(FS) / CALLS_PER_SECOND;
        let frames = (1093.0 * per_call).ceil() as usize + 1;
        let weights: Vec<f32> = (0..frames).map(|_| f.advance(200.0, FS).weight).collect();
        assert!(weights.windows(2).all(|w| w[1] >= w[0]));
        assert_eq!(*weights.last().unwrap(), 1.0);
        let before = weights[(1092.0 * per_call) as usize - 1];
        assert!(before < 1.0, "not before call 1093: {before}");
        // the routine's integer weight after 10 calls
        assert_eq!((10 * STEP) as f32 / FULL as f32, 300.0 / 32_768.0);
    }

    #[test]
    fn a_change_during_a_fade_waits_and_park_forgets() {
        let mut f = FwDelayFade::default();
        f.advance(100.0, FS);
        f.advance(200.0, FS);
        let t = f.advance(300.0, FS);
        assert_eq!((t.new, t.old), (200.0, 100.0));
        f.park();
        let t = f.advance(300.0, FS);
        assert_eq!((t.new, t.weight), (300.0, 1.0));
    }

    /// Output of an organ chain whose time jumps while a ramp of clicks-free sine runs.
    fn run(fade: bool, unit: DelayUnit, analog: bool) -> Vec<f32> {
        let mut c = LayerFxChain::new(FS);
        c.delay_unit = unit;
        c.firmware_fx.delay_time_fade = fade;
        c.delay_enabled = true;
        c.delay_analog = analog;
        c.delay_time_ms = 100.0;
        c.delay_mix = 1.0;
        c.delay_feedback = 0.0;
        (0..24_000)
            .map(|n| {
                if n == 12_000 {
                    c.delay_time_ms = 137.3;
                }
                let x = 0.3 * (n as f32 * 0.02).sin();
                c.process_delay(x, x, 120.0, 1.0 / FS)[0]
            })
            .collect()
    }

    fn largest_step(x: &[f32]) -> f32 {
        x.windows(2).fold(0.0, |m, w| m.max((w[1] - w[0]).abs()))
    }

    #[test]
    fn the_switch_removes_the_jump_of_an_organ_digital_delay_only() {
        let (off, on) = (
            run(false, DelayUnit::Organ, false),
            run(true, DelayUnit::Organ, false),
        );
        assert_eq!(off[..12_000], on[..12_000], "same until the time moves");
        let (j_off, j_on) = (largest_step(&off[11_990..]), largest_step(&on[11_990..]));
        assert!(j_on < 0.5 * j_off, "jump {j_on} against {j_off}");
        // after the fade both read the new tap
        assert_eq!(off[20_000..], on[20_000..]);
        for unit in [DelayUnit::Piano, DelayUnit::Synth] {
            assert_eq!(run(true, unit, false), run(false, unit, false));
        }
        assert_eq!(
            run(true, DelayUnit::Organ, true),
            run(false, DelayUnit::Organ, true)
        );
    }

    #[test]
    fn the_stage_runs_on_organ_units_only() {
        assert!(FwDelayFade::applies(DelayUnit::Organ));
        assert!(!FwDelayFade::applies(DelayUnit::Piano));
        assert!(!FwDelayFade::applies(DelayUnit::Synth));
    }
}

//! The extra frames of the firmware delay's feedback loop, opt-in with
//! `FirmwareFx::delay_loop_latency`.
//!
//! VERIFIED (port [`super::FwDelay`], held to the `sharc-fx` oracle): `0x1206B0` makes its sends
//! from the taps of the **previous** call (`c[0x1D..0x20]`), and filters and writes them one call
//! later again. So with the first echo `D` frames after the input, the repeats follow every
//! `D + 2` frames of the unit, not every `D` (`tests_delay_routine_null`).

use super::fw_delay_analog::DelayUnit;

/// Frames of the unit's rate the loop is longer than the first echo: one call. VERIFIED (above).
const LOOP_FRAMES: f64 = 2.0;
/// History kept, in host frames: enough for two piano unit frames at 384 kHz (17.7).
const LEN: usize = 24;

/// The last taps of one layer's delay, for the feedback path.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct FwDelayLoop {
    taps: [[f32; 2]; LEN],
    at: usize,
}

impl Default for FwDelayLoop {
    fn default() -> Self {
        Self {
            taps: [[0.0; 2]; LEN],
            at: 0,
        }
    }
}

impl FwDelayLoop {
    /// Stores `tap` and returns the tap of two unit frames ago, interpolated between host frames.
    pub(super) fn process(&mut self, tap: [f32; 2], sample_rate: f32, unit: DelayUnit) -> [f32; 2] {
        self.at = (self.at + 1) % LEN;
        self.taps[self.at] = tap;
        let delay = (LOOP_FRAMES * f64::from(sample_rate) / unit.frame_rate_hz())
            .clamp(0.0, (LEN - 2) as f64);
        let (whole, frac) = (delay as usize, delay.fract() as f32);
        let get = |back: usize| self.taps[(self.at + LEN - back) % LEN];
        let (a, b) = (get(whole), get(whole + 1));
        [0, 1].map(|ch| a[ch] + frac * (b[ch] - a[ch]))
    }

    /// Forgets the history (delay off, or the switch off).
    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::organ::FIRMWARE_FRAME_RATE_HZ;

    fn impulse(rate: f32, unit: DelayUnit) -> Vec<f32> {
        let mut d = FwDelayLoop::default();
        (0..8)
            .map(|n| d.process([f32::from(u8::from(n == 0)); 2], rate, unit)[0])
            .collect()
    }

    #[test]
    fn at_the_unit_rate_the_tap_comes_two_frames_later() {
        let fs = FIRMWARE_FRAME_RATE_HZ as f32;
        for (unit, rate) in [(DelayUnit::Piano, fs), (DelayUnit::Synth, 2.0 * fs)] {
            let out = impulse(rate, unit);
            assert!((out[2] - 1.0).abs() < 1e-6, "{out:?}");
            assert!(out
                .iter()
                .enumerate()
                .all(|(n, v)| n == 2 || v.abs() < 1e-6));
        }
    }

    #[test]
    fn a_host_rate_splits_the_tap_and_clear_forgets_it() {
        // two synth frames are 1.106 frames at 48 kHz
        let out = impulse(48_000.0, DelayUnit::Synth);
        assert!(out[1] > 0.85 && out[2] > 0.05 && (out[1] + out[2] - 1.0).abs() < 1e-6);
        let mut d = FwDelayLoop::default();
        d.process([1.0; 2], 48_000.0, DelayUnit::Synth);
        d.clear();
        assert_eq!(d, FwDelayLoop::default());
    }
}

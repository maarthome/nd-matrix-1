//! MST CLK tap tempo / KBS (manual p.40) and TRANSP ON/SET.

use super::model::KbsMode;

/// A gap longer than this restarts the tap sequence.
///
/// ASSUMED: 2 s; the manual only says to tap at least four times (p.40).
pub const TAP_RESET_MS: u32 = 2000;
/// Taps needed before a tempo is derived (manual p.40: "a minimum of four times").
pub const MIN_TAPS: usize = 4;
/// Tempo range of the dial.
pub const BPM_RANGE: (f32, f32) = (30.0, 300.0);
/// Fastest tapped tempo.
///
/// VERIFIED (ARM, OS v1.66, `tools/arm_tap_tempo.py`): a faster series stops at 240 BPM.
pub const TAP_MAX_BPM: f32 = 240.0;
/// Taps kept: four intervals.
///
/// VERIFIED (ARM, OS v1.66, `tools/arm_tap_tempo.py`, the five and eleven tap cases).
const TAP_WINDOW: usize = 5;

/// Master Clock panel state.
#[derive(Debug, Clone, PartialEq)]
pub struct ClockUi {
    pub bpm: f32,
    pub kbs: KbsMode,
    /// Beat `0..4` of the engine clock (the lit box of the Master Clock popup).
    pub beat: u8,
    /// `--legacy-tap-tempo`: average seven intervals and allow 300 BPM.
    pub legacy_tap: bool,
    last_step: Option<u8>,
    taps: [u32; 8],
    count: usize,
}

impl Default for ClockUi {
    fn default() -> Self {
        Self {
            bpm: 120.0,
            kbs: KbsMode::Off,
            beat: 0,
            legacy_tap: false,
            last_step: None,
            taps: [0; 8],
            count: 0,
        }
    }
}

impl ClockUi {
    /// A TAP at `now_ms`. Returns the new tempo once [`MIN_TAPS`] taps are in.
    pub fn tap(&mut self, now_ms: u32) -> Option<f32> {
        if self.count > 0 && now_ms.saturating_sub(self.taps[self.count - 1]) > TAP_RESET_MS {
            self.count = 0;
        }
        let (window, max) = if self.legacy_tap {
            (self.taps.len(), BPM_RANGE.1)
        } else {
            (TAP_WINDOW, TAP_MAX_BPM)
        };
        while self.count >= window {
            self.taps.copy_within(1.., 0);
            self.count -= 1;
        }
        self.taps[self.count] = now_ms;
        self.count += 1;
        if self.count < MIN_TAPS {
            return None;
        }
        let span = self.taps[self.count - 1].saturating_sub(self.taps[0]) as f32;
        let avg = span / (self.count - 1) as f32;
        if avg <= 0.0 {
            return None;
        }
        self.bpm = (60_000.0 / avg).clamp(BPM_RANGE.0, max);
        Some(self.bpm)
    }
}

/// TRANSP ON/SET state (manual p.40): +/-6 semitones, per program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TransposeUi {
    pub on: bool,
    pub semitones: i8,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_taps_at_500_ms_make_120_bpm() {
        let mut c = ClockUi::default();
        c.bpm = 90.0;
        assert_eq!(c.tap(0), None);
        assert_eq!(c.tap(500), None);
        assert_eq!(c.tap(1000), None);
        let bpm = c.tap(1500).unwrap();
        assert!((bpm - 120.0).abs() < 0.01, "{bpm}");
    }

    #[test]
    fn a_long_gap_restarts_the_sequence() {
        let mut c = ClockUi::default();
        for t in [0, 400, 800] {
            c.tap(t);
        }
        assert_eq!(
            c.tap(800 + TAP_RESET_MS + 1),
            None,
            "restarted: one tap only"
        );
    }

    #[test]
    fn tempo_is_clamped_and_taps_keep_refining() {
        let mut c = ClockUi::default();
        for i in 0..12 {
            c.tap(i * 100); // 600 bpm requested
        }
        assert_eq!(c.bpm, TAP_MAX_BPM);
    }

    #[test]
    fn a_tempo_is_the_mean_of_the_last_four_intervals() {
        // 600 ms apart, then 500 ms: legacy still averages the older intervals
        let times = [0, 600, 1200, 1800, 2400, 2900, 3400, 3900, 4400];
        for (legacy, want) in [(false, 120.0), (true, 60_000.0 * 7.0 / 3800.0)] {
            let mut c = ClockUi {
                legacy_tap: legacy,
                ..ClockUi::default()
            };
            for t in times {
                c.tap(t);
            }
            assert!((c.bpm - want).abs() < 0.01, "{legacy} {}", c.bpm);
        }
    }
}

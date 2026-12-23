//! Pedal speed from the controller values.
//!
//! A continuous pedal sends intermediate values, so the time it spends between leaving a stop and
//! crossing the switching point is how fast the foot moved. A switch pedal jumps in one message and
//! reads as fast.

/// Travel time that halves the speed.
/// ASSUMED: a quick foot crosses the pedal in well under 0.1 s, a deliberate one in about 0.3 s.
const HALF_SPEED_TRAVEL_S: f32 = 0.12;

/// Values at or beyond these are "at rest" against a stop.
const REST_UP: u8 = 4;
const REST_DOWN: u8 = 123;

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Travel {
    value: u8,
    /// Frame at which the pedal last left a stop, while it is still moving.
    left_at: Option<u64>,
}

impl Travel {
    /// Feeds a controller value seen at frame `now`.
    pub(super) fn observe(&mut self, value: u8, now: u64) {
        // The same value arrives twice (raw message, then the pedal router): not a movement.
        if value == self.value {
            return;
        }
        let resting = |v: u8| v <= REST_UP || v >= REST_DOWN;
        if resting(value) {
            // Keep the start time for the message that reaches the other stop.
            if resting(self.value) {
                self.left_at = None;
            }
        } else if resting(self.value) {
            self.left_at = Some(now);
        }
        self.value = value;
    }

    /// Speed `0..=1` of the movement that reaches the switching point at frame `now`.
    pub(super) fn speed(&self, now: u64, sample_rate: f32) -> f32 {
        let travel_s = self
            .left_at
            .map_or(0.0, |t| now.saturating_sub(t) as f32 / sample_rate);
        HALF_SPEED_TRAVEL_S / (HALF_SPEED_TRAVEL_S + travel_s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_jump_is_fast_and_a_ramp_is_slow() {
        let mut jump = Travel::default();
        jump.observe(127, 1000);
        assert_eq!(jump.speed(1000, 48_000.0), 1.0);

        let mut ramp = Travel::default();
        for (i, v) in [10u8, 25, 40, 55, 70].into_iter().enumerate() {
            ramp.observe(v, i as u64 * 2400);
        }
        assert!(ramp.speed(4 * 2400, 48_000.0) < 0.5);
    }

    #[test]
    fn resting_again_forgets_the_old_movement() {
        let mut t = Travel::default();
        t.observe(30, 0);
        t.observe(0, 100);
        t.observe(0, 200);
        t.observe(127, 96_000);
        assert_eq!(t.speed(96_000, 48_000.0), 1.0);
    }
}

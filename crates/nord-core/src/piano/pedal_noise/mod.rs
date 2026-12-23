//! Modelled mechanical noise of the piano pedals (opt-in, `PianoLayer::modeled_pedal_noise`).
//!
//! The instrument plays a recording from a `.npdl` companion file that we do not have
//! (`docs/research/piano-pedal-noise-resonance.md`), so nothing here is firmware. It is a
//! synthesis from published methods, ASSUMED throughout and judged by ear:
//! `docs/research/piano-pedal-noise-synthesis.md`.
//!
//! Each movement feeds three layers: a knock into a modal body ([`bank`]), a felt rustle of
//! band-limited noise, decorrelated between the two channels, and a short stop click. Pedal down
//! also leaves a quiet low rumble while the dampers stay up, and a send into the freed strings.
//! Everything is fixed-size: no allocation, lock or I/O, and one seed gives one rendering.

mod bank;
mod event;
mod noise;
mod speed;

use bank::{Bank, MODES};
use event::{Event, Kind, KINDS};
use noise::{Band, Rng};
use speed::Travel;

/// Output scale of the whole model.
/// EMPIRICAL: set so that a fast pedal-down renders at about the RMS of the older filtered-noise
/// thump on the factory White Grand program, so that the two compare by character and not by
/// loudness (`ns4 render-patch`, numbers in `docs/research/piano-pedal-noise-synthesis.md`).
const LEVEL: f32 = 0.022;

/// ASSUMED rumble of the freed strings and board after pedal down: level against the knock and
/// time to -60 dB. A sample library's pedal down rings for seconds at about 77 Hz (same note).
const RUMBLE_LEVEL: f32 = 0.10;
const RUMBLE_T60_S: f32 = 3.0;
/// How fast the landing dampers end the rumble.
const RUMBLE_DAMPED_T60_S: f32 = 0.15;

/// Send into the string resonators, ASSUMED close to the older brush excitation.
const STRING_SEND: f32 = 0.012;

/// Pedal noise generator of one piano layer.
#[derive(Debug, Clone)]
pub(super) struct PedalNoise {
    sample_rate: f32,
    rng: Rng,
    bank: Bank,
    events: [Event; 4],
    travel: Travel,
    now: u64,
    rustle_bands: [Band; 2],
    click_band: Band,
    click_pan: [f32; 2],
    rumble_band: [Band; 2],
    rumble: f32,
    rumble_decay: f32,
    string_band: Band,
    awake: bool,
}

impl PedalNoise {
    pub(super) fn new(sample_rate: f32, seed: u32) -> Self {
        let mut rng = Rng::new(seed);
        let bank = Bank::new(sample_rate, &mut rng);
        Self {
            sample_rate,
            bank,
            rng,
            events: KINDS.map(Event::idle),
            travel: Travel::default(),
            now: 0,
            rustle_bands: [Band::new(350.0, 1800.0, sample_rate); 2],
            click_band: Band::new(900.0, 2400.0, sample_rate),
            click_pan: [1.0, 1.0],
            rumble_band: [Band::new(45.0, 95.0, sample_rate); 2],
            rumble: 0.0,
            rumble_decay: 0.0,
            string_band: Band::new(100.0, 1200.0, sample_rate),
            awake: false,
        }
    }

    /// Every sustain controller value, moving or not: the pedal speed comes from these.
    pub(super) fn observe_damper(&mut self, value: u8) {
        self.travel.observe(value, self.now);
    }

    /// The dampers left (`down`) or returned to the strings.
    pub(super) fn damper(&mut self, down: bool) {
        let speed = self.travel.speed(self.now, self.sample_rate);
        let t60 = if down {
            self.rumble = RUMBLE_LEVEL * (0.3 + 0.7 * speed) * self.rng.gain_jitter(2.0);
            RUMBLE_T60_S
        } else {
            RUMBLE_DAMPED_T60_S
        };
        self.rumble_decay = (-6.907_755 / (t60 * self.sample_rate)).exp();
        let kind = if down {
            Kind::DamperDown
        } else {
            Kind::DamperUp
        };
        self.start(kind, speed);
    }

    /// Soft (una corda) pedal moved; `value` is the controller value of the movement.
    pub(super) fn soft(&mut self, value: u8) {
        self.start(Kind::SoftShift, switch_speed(value));
    }

    /// Sostenuto pedal moved.
    pub(super) fn sostenuto(&mut self, value: u8) {
        self.start(Kind::Sostenuto, switch_speed(value));
    }

    fn start(&mut self, kind: Kind, speed: f32) {
        let angle = std::f32::consts::FRAC_PI_4 * (1.0 + 0.6 * self.rng.bipolar());
        self.click_pan = [angle.cos(), angle.sin()];
        self.events[kind as usize].start(speed, self.sample_rate, &mut self.rng);
        self.awake = true;
    }

    /// One frame: left, right and the send into the string resonators.
    #[inline]
    pub(super) fn next_frame(&mut self) -> [f32; 3] {
        self.now += 1;
        if !self.awake {
            return [0.0; 3];
        }
        let mut force = [0.0f32; MODES];
        let (mut rustle, mut click, mut strings) = (0.0f32, 0.0f32, 0.0f32);
        let mut moving = false;
        for e in &mut self.events {
            moving |= e.active();
            let feed = e.step(&mut force);
            rustle += feed.rustle;
            click += feed.click;
            strings += feed.strings;
        }
        let [mut l, mut r] = self.bank.process(&force);

        // Felt: partly common, partly independent in each ear.
        let common = self.rng.bipolar();
        let side_l = 0.7 * common + 0.7 * self.rng.bipolar();
        let side_r = 0.7 * common + 0.7 * self.rng.bipolar();
        l += 0.30 * self.rustle_bands[0].process(side_l * rustle);
        r += 0.30 * self.rustle_bands[1].process(side_r * rustle);

        let tick = self.click_band.process(self.rng.bipolar() * click);
        l += tick * self.click_pan[0];
        r += tick * self.click_pan[1];

        // The narrow low band passes little of the noise; the gain makes it up.
        let low_l = self.rng.bipolar();
        let low_r = self.rng.bipolar();
        l += 4.0 * self.rumble_band[0].process(low_l * self.rumble);
        r += 4.0 * self.rumble_band[1].process(low_r * self.rumble);
        self.rumble *= self.rumble_decay;
        if self.rumble < 1e-4 {
            self.rumble = 0.0;
        }

        let send = self.string_band.process(common * strings) * STRING_SEND;
        self.awake = moving || self.rumble > 0.0 || self.bank.ringing();
        [l * LEVEL, r * LEVEL, send]
    }
}

/// Speed of a switch-like pedal that only reports its value (release values are small).
/// ASSUMED: the soft and sostenuto pedals move at a middling speed.
fn switch_speed(value: u8) -> f32 {
    0.4 + 0.4 * f32::from(value.min(127)) / 127.0
}

#[cfg(test)]
mod speed_tests {
    use super::*;

    #[test]
    fn switch_pedals_move_at_a_middling_speed() {
        assert_eq!(switch_speed(0), 0.4);
        assert!((switch_speed(255) - 0.8).abs() < 1e-6);
    }
}

#[cfg(test)]
mod tests;

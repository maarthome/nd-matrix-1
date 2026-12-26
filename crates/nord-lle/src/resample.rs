//! DSP frame rate (43,402.34 Hz) to host rate, stereo, streaming (bean `ns4-lla8`).
//!
//! A Kaiser-windowed sinc held as a polyphase table with linear interpolation between phases.
//! The position is an exact rational (`1,388,875 / (32 * out_rate)` input frames per output frame),
//! so it never drifts. All memory is taken in [`Resampler::new`]; [`Resampler::push`] and
//! [`Resampler::pop`] do not allocate, lock or do I/O.
//!
//! Filter and error bound (checked by the tests below), with `m = min(43,402.34, out_rate)`:
//! * flat to `0.437 m` (19 kHz for host rates of 43.4 kHz and up) within 0.01 dB,
//! * images and aliases of a tone in that band are at least 80 dB under it,
//! * a tone above `0.5 m` of a down-converting ratio is at least 80 dB down,
//! * delay of `taps / 2` input frames ([`Resampler::delay_s`]): 1.1 ms when up-converting.
//!
//! This filter is the engine's own host edge, not a model of the keyboard's DAC or analog stage.

use nord_sharc::audio_clock::FRAME_RATE_HZ;

/// Numerator of the frame rate: `F = 1,388,875 / 32` Hz (`audio_clock::FRAME_RATE_HZ`; the
/// provenance of the value is there).
const RATE_NUM: u64 = 1_388_875;
/// Denominator of the frame rate.
const RATE_DEN: u64 = 32;

/// Host rates accepted by [`Resampler::new`], Hz.
///
/// ASSUMED: covers every rate an audio host offers; outside it the table gets silly.
pub const MIN_RATE: u32 = 8_000;
/// Upper end of the accepted host rates, Hz (ASSUMED, as [`MIN_RATE`]).
pub const MAX_RATE: u32 = 384_000;

/// Taps of the up-converting filter (down-converting ratios scale it up).
///
/// ASSUMED design choice: with [`KAISER_BETA`] the transition is about 0.06 of the input rate,
/// which fits between the 19 kHz pass band and the 21.7 kHz Nyquist; the module tests measure it.
const BASE_TAPS: usize = 96;
/// Filter phases in the table (ASSUMED: linear interpolation error under -90 dB, tested).
const PHASES: usize = 512;
/// Kaiser window shape for about 90 dB side lobes (ASSUMED design choice, `0.1102 (A - 8.7)`).
const KAISER_BETA: f64 = 8.96;
/// Cutoff as a fraction of the lower of the two rates (ASSUMED design choice, centre of the
/// transition between 0.437 and 0.5).
const CUTOFF: f64 = 0.469;

/// Zeroth-order modified Bessel function of the first kind (series).
fn bessel_i0(x: f64) -> f64 {
    let (mut sum, mut term) = (1.0, 1.0);
    for k in 1..64 {
        term *= (x / (2.0 * f64::from(k))).powi(2);
        sum += term;
        if term < 1e-18 * sum {
            break;
        }
    }
    sum
}

/// Table of `PHASES + 1` rows of `taps` coefficients, each row with unity DC gain.
fn kernel(taps: usize, cutoff: f64) -> Box<[f32]> {
    let half = taps as f64 / 2.0;
    let norm = bessel_i0(KAISER_BETA);
    let mut table = vec![0.0f32; (PHASES + 1) * taps];
    for (p, row) in table.chunks_exact_mut(taps).enumerate() {
        let frac = p as f64 / PHASES as f64;
        let mut h = vec![0.0f64; taps];
        for (j, v) in h.iter_mut().enumerate() {
            let x = j as f64 - (half - 1.0) - frac;
            let w = (1.0 - (x / half).powi(2)).max(0.0).sqrt();
            let a = std::f64::consts::PI * 2.0 * cutoff * x;
            let sinc = if a.abs() < 1e-9 { 1.0 } else { a.sin() / a };
            *v = sinc * bessel_i0(KAISER_BETA * w) / norm;
        }
        let dc: f64 = h.iter().sum();
        for (o, v) in row.iter_mut().zip(&h) {
            *o = (v / dc) as f32;
        }
    }
    table.into_boxed_slice()
}

/// Streaming stereo resampler from the DSP frame rate to `out_rate`.
pub struct Resampler {
    out_rate: u32,
    taps: usize,
    table: Box<[f32]>,
    /// The last `taps` input frames, stored twice so every window is one slice.
    left: Box<[f32]>,
    right: Box<[f32]>,
    write: usize,
    /// Position between two input frames, in units of `1 / den`.
    frac: u64,
    /// `32 * out_rate`.
    den: u64,
    /// Input frames still to push before the next output frame.
    need: u64,
}

impl Resampler {
    /// Builds the table and the history (the only allocations).
    pub fn new(out_rate: u32) -> Result<Self, String> {
        if !(MIN_RATE..=MAX_RATE).contains(&out_rate) {
            return Err(format!(
                "host rate {out_rate} Hz is outside {MIN_RATE}..={MAX_RATE}"
            ));
        }
        let ratio = (f64::from(out_rate) / FRAME_RATE_HZ).min(1.0);
        let taps = ((BASE_TAPS as f64 / ratio).ceil() as usize + 1) & !1;
        Ok(Self {
            out_rate,
            taps,
            table: kernel(taps, CUTOFF * ratio),
            left: vec![0.0; 2 * taps].into_boxed_slice(),
            right: vec![0.0; 2 * taps].into_boxed_slice(),
            write: 0,
            frac: 0,
            den: RATE_DEN * u64::from(out_rate),
            need: 1,
        })
    }

    pub fn out_rate(&self) -> u32 {
        self.out_rate
    }

    /// Group delay in seconds.
    pub fn delay_s(&self) -> f64 {
        (self.taps / 2) as f64 / FRAME_RATE_HZ
    }

    /// Forgets the input history and the position (no allocation).
    pub fn reset(&mut self) {
        self.left.fill(0.0);
        self.right.fill(0.0);
        (self.write, self.frac, self.need) = (0, 0, 1);
    }

    /// Whether [`Self::pop`] needs another [`Self::push`] first.
    pub fn wants_input(&self) -> bool {
        self.need > 0
    }

    /// Takes one input frame. Only call it while [`Self::wants_input`].
    pub fn push(&mut self, l: f32, r: f32) {
        let (w, n) = (self.write, self.taps);
        (self.left[w], self.left[w + n]) = (l, l);
        (self.right[w], self.right[w + n]) = (r, r);
        self.write = (w + 1) % n;
        self.need = self.need.saturating_sub(1);
    }

    /// The next output frame, or `None` while [`Self::wants_input`].
    pub fn pop(&mut self) -> Option<(f32, f32)> {
        if self.need > 0 {
            return None;
        }
        let at = self.frac * PHASES as u64;
        let phase = (at / self.den) as usize;
        let t = (at % self.den) as f32 / self.den as f32;
        let n = self.taps;
        let a = &self.table[phase * n..(phase + 1) * n];
        let b = &self.table[(phase + 1) * n..(phase + 2) * n];
        let l = &self.left[self.write..self.write + n];
        let r = &self.right[self.write..self.write + n];
        let (mut ol, mut or) = (0.0f32, 0.0f32);
        for j in 0..n {
            let h = a[j] + t * (b[j] - a[j]);
            ol += h * l[j];
            or += h * r[j];
        }
        self.frac += RATE_NUM;
        self.need = self.frac / self.den;
        self.frac %= self.den;
        Some((ol, or))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Resamples a unit sine of `hz` and returns `n` settled output samples.
    fn sine(out_rate: u32, hz: f64, n: usize) -> Vec<f64> {
        let mut rs = Resampler::new(out_rate).unwrap();
        let w = std::f64::consts::TAU * hz / FRAME_RATE_HZ;
        let (mut i, mut out) = (0u64, Vec::with_capacity(n + 1024));
        while out.len() < n + 1024 {
            while rs.wants_input() {
                let v = (w * i as f64).sin() as f32;
                rs.push(v, -v);
                i += 1;
            }
            let (l, r) = rs.pop().unwrap();
            assert_eq!(l, -r);
            out.push(f64::from(l));
        }
        out.split_off(1024)
    }

    /// `(amplitude of hz, rms of everything else)` by a least-squares fit at `rate`.
    fn fit(x: &[f64], rate: u32, hz: f64) -> (f64, f64) {
        let w = std::f64::consts::TAU * hz / f64::from(rate);
        let (mut ss, mut sc, mut cc, mut xs, mut xc) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for (i, v) in x.iter().enumerate() {
            let (s, c) = (w * i as f64).sin_cos();
            ss += s * s;
            sc += s * c;
            cc += c * c;
            xs += v * s;
            xc += v * c;
        }
        let det = ss * cc - sc * sc;
        let (a, b) = ((xs * cc - xc * sc) / det, (xc * ss - xs * sc) / det);
        let rest: f64 = x
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let (s, c) = (w * i as f64).sin_cos();
                (v - a * s - b * c).powi(2)
            })
            .sum();
        (a.hypot(b), (rest / x.len() as f64).sqrt())
    }

    fn db(x: f64) -> f64 {
        20.0 * x.log10()
    }

    #[test]
    fn the_pass_band_is_flat_and_images_are_80_db_down() {
        for rate in [32_000, 44_100, 48_000, 96_000, 192_000] {
            let top = 0.437 * f64::from(rate).min(FRAME_RATE_HZ);
            for hz in [55.0, 1_000.0, 0.5 * top, top] {
                let (amp, rest) = fit(&sine(rate, hz, 8192), rate, hz);
                assert!(db(amp).abs() < 0.01, "{rate} {hz}: {} dB", db(amp));
                // against the rms of the unit sine
                let r = db(rest * std::f64::consts::SQRT_2);
                assert!(r < -80.0, "{rate} {hz}: residual {r} dB");
            }
        }
    }

    #[test]
    fn a_tone_above_the_host_nyquist_does_not_alias() {
        for (rate, hz) in [(32_000, 16_100.0), (32_000, 20_000.0), (22_050, 15_000.0)] {
            let x = sine(rate, hz, 8192);
            let rms = (x.iter().map(|v| v * v).sum::<f64>() / x.len() as f64).sqrt();
            let r = db(rms * std::f64::consts::SQRT_2);
            assert!(r < -80.0, "{rate} {hz}: {r} dB");
        }
    }

    #[test]
    fn the_position_is_exact_over_a_long_run() {
        // 48,000 output frames are 1 s: ceil(48,000 * F / 48,000) input frames, no drift
        let mut rs = Resampler::new(48_000).unwrap();
        let (mut pushed, mut popped) = (0u64, 0u64);
        while popped < 48_000 {
            while rs.wants_input() {
                rs.push(0.0, 0.0);
                pushed += 1;
            }
            rs.pop().unwrap();
            popped += 1;
        }
        assert_eq!(pushed, 1 + 47_999 * RATE_NUM / (RATE_DEN * 48_000));
        assert_eq!(RATE_NUM as f64 / RATE_DEN as f64, FRAME_RATE_HZ);
    }

    #[test]
    fn rates_are_bounded_and_reset_forgets_history() {
        assert!(Resampler::new(MIN_RATE - 1).is_err());
        assert!(Resampler::new(MAX_RATE + 1).is_err());
        let mut rs = Resampler::new(48_000).unwrap();
        assert!((rs.delay_s() - 48.0 / FRAME_RATE_HZ).abs() < 1e-12);
        for _ in 0..200 {
            while rs.wants_input() {
                rs.push(1.0, 1.0);
            }
            rs.pop();
        }
        rs.reset();
        rs.push(0.0, 0.0);
        assert_eq!(rs.pop(), Some((0.0, 0.0)));
        assert_eq!(rs.out_rate(), 48_000);
    }
}

//! The Amp drive of a chain with no OS update file (D128, D1371): a `tanh` stage whose
//! small-signal gain and ceiling follow the level of the firmware drive stage. It stands in for
//! the stage of the six Amp models (ahead of the biquad cabinet) and for the clean drive. With the
//! file nothing here runs.
//!
//! At drive `d` (`0 ..= 1`), with `G = g0 + g1 d` dB and `C = min(c0 - k min(d, 0.75), 0)` dBFS:
//! `sat = C tanh(G x / C)` and `y = lin + min(20 d, 1) (sat - lin)`, where `lin` is `G x` for an
//! Amp model and `x` (the dry sample) for the clean drive.
//!
//! EMPIRICAL: the four scalars of each [`Law`] are least squares fits of the RMS level in dB
//! against this emulator's own render **with** the v1.66 file (no hardware clip): 11 drive values
//! `0.0 ..= 1.0` (10 for the clean drive, without 0), a two tone, a 4 note chord, a struck note and
//! pink noise, each at -42, -36, -30, -24, -18, -12 and -6 dBFS RMS, 48 kHz, one layer chain, then
//! rounded. RMS error over those cases: clean drive 0.4 dB; Twin 1.9, Twin II 1.4, JC 2.7,
//! JC II 3.0, Small 2.4, Small II 3.3 dB. Worst single case: 1 dB clean, 8 dB for an Amp model
//! (JC at drive 0), which is the biquad cabinet's tone against the firmware FIR and no gain can
//! remove it. A pure tone under 200 Hz through Small II is up to 19 dB too loud for the same reason.

use super::{fw_amp_types, LayerFxChain};

/// The ceiling stops falling at this drive.
const KNEE: f32 = 0.75;
/// The output of [`soft_limit`] is the input below this magnitude (-3.1 dBFS).
const LIMIT_KNEE: f32 = 0.7;
/// ASSUMED: its bound (-0.9 dBFS), which leaves room for the overshoot of the filters and rate
/// converter behind it (0.5 dB seen with a bound of 1.0, checked by `tests/amp_fallback_level.rs`).
const LIMIT_CEILING: f32 = 0.9;

/// `(g0, g1, c0, k)` of one drive law, all in dB (module docs).
#[derive(Debug, Clone, Copy)]
struct Law(f32, f32, f32, f32);

/// EMPIRICAL (module docs): Amp types 1 ..= 6 (Twin, Twin II, JC, JC II, Small, Small II).
const AMP_LAWS: [Law; 6] = [
    Law(-0.5, 20.0, -4.5, 27.5),
    Law(1.0, 19.0, -2.0, 26.0),
    Law(-4.0, 19.0, -13.0, 27.0),
    Law(-1.0, 6.5, -1.0, 40.5),
    Law(-3.0, 18.0, -5.5, 26.0),
    Law(1.5, 16.0, -3.0, 26.5),
];
/// EMPIRICAL (module docs): the drive of a layer with no Amp model.
const CLEAN_LAW: Law = Law(-3.0, 22.5, 1.0, 25.5);

/// The stage at one setting.
#[derive(Debug, Clone, Copy)]
pub(super) struct FallbackDrive {
    /// Gain of the linear path.
    linear: f32,
    /// Small-signal gain of the saturated path.
    gain: f32,
    /// Bound of the saturated path, `<= 1`.
    ceiling: f32,
    /// Share of the saturated path.
    mix: f32,
}

impl FallbackDrive {
    fn with_law(Law(g0, g1, c0, k): Law, drive: f32) -> Self {
        let d = drive.clamp(0.0, 1.0);
        let lin = |db: f32| 10.0f32.powf(db / 20.0);
        let gain = lin(g0 + g1 * d);
        Self {
            linear: gain,
            gain,
            ceiling: lin((c0 - k * d.min(KNEE)).min(0.0)),
            mix: (20.0 * d).min(1.0),
        }
    }

    /// The stage of Amp type `kind` (`1 ..= 6`).
    fn amp(kind: u8, drive: f32) -> Option<Self> {
        let law = AMP_LAWS.get(usize::from(kind).checked_sub(1)?)?;
        Some(Self::with_law(*law, drive))
    }

    /// The clean drive: at drive 0 the input itself.
    fn clean(drive: f32) -> Self {
        Self {
            linear: 1.0,
            ..Self::with_law(CLEAN_LAW, drive)
        }
    }

    /// One frame.
    #[inline]
    pub(super) fn apply(&self, frame: [f32; 2]) -> [f32; 2] {
        frame.map(|x| {
            let lin = self.linear * x;
            let sat = self.ceiling * (self.gain * x / self.ceiling).tanh();
            lin + self.mix * (sat - lin)
        })
    }
}

/// Keeps the biquad cabinet's output under full scale: unchanged below `LIMIT_KNEE`, then a
/// `tanh` knee that never passes `LIMIT_CEILING`.
#[inline]
pub(super) fn soft_limit(x: f32) -> f32 {
    let a = x.abs();
    if a <= LIMIT_KNEE {
        return x;
    }
    let room = LIMIT_CEILING - LIMIT_KNEE;
    (LIMIT_KNEE + room * ((a - LIMIT_KNEE) / room).tanh()).copysign(x)
}

impl LayerFxChain {
    /// The stand-in for the firmware drive stage: the switch is on, the Amp model has one and the
    /// file is absent.
    pub(super) fn amp_fallback(&self) -> Option<FallbackDrive> {
        if !self.firmware_fx.amp || self.amp_tables.is_some() {
            return None;
        }
        let kind = fw_amp_types::type_for(self.amp_cabinet, self.amp_variation)?;
        FallbackDrive::amp(kind, self.drive_amount)
    }

    /// The stand-in for the clean drive, where it would run but the file is absent.
    pub(super) fn clean_drive_fallback(&self) -> Option<FallbackDrive> {
        (self.amp_tables.is_none() && self.clean_drive_wanted())
            .then(|| FallbackDrive::clean(self.drive_amount))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::{AmpCabinet, ReverbModel};

    /// A default chain with no update file.
    fn chain(cab: AmpCabinet, drive: f32) -> LayerFxChain {
        let mut fx = LayerFxChain::new(48_000.0);
        fx.amp_tables = None;
        fx.reverb_model = ReverbModel::Off;
        fx.amp_cabinet = cab;
        fx.drive_amount = drive;
        fx
    }

    fn rms_db(fx: &mut LayerFxChain) -> f64 {
        let (mut sum, mut n) = (0.0f64, 0.0f64);
        for k in 0..24_000 {
            let t = k as f32 / 48_000.0;
            let tone = |hz: f32| (std::f32::consts::TAU * hz * t).sin();
            let x = 0.15 * (tone(220.0) + tone(1500.0));
            let y = fx.process_frame([x, x])[0];
            if k >= 6_000 {
                sum += f64::from(y).powi(2);
                n += 1.0;
            }
        }
        10.0 * (sum / n).log10()
    }

    /// The clean drive stand-in against the levels of the firmware routine, recorded from this
    /// chain with the v1.66 file. Organ units run it under `To Rotary` too.
    #[test]
    fn the_clean_drive_without_the_file_is_level_matched() {
        for (cab, organ) in [(AmpCabinet::Off, false), (AmpCabinet::ToRotary, true)] {
            for (drive, want) in [(0.3, -14.24), (0.7, -17.81)] {
                let mut fx = chain(cab, drive);
                fx.organ_unit = organ;
                let got = rms_db(&mut fx);
                assert!((got - want).abs() < 1.0, "{cab:?} {drive}: {got} dB");
            }
        }
    }

    #[test]
    fn the_stand_ins_exist_only_without_the_file() {
        let mut fx = chain(AmpCabinet::Twin, 0.5);
        assert!(fx.amp_fallback().is_some() && fx.clean_drive_fallback().is_none());
        fx.amp_cabinet = AmpCabinet::Off;
        assert!(fx.amp_fallback().is_none() && fx.clean_drive_fallback().is_some());
        fx.amp_tables = Some(super::super::drive_image::test_tables());
        assert!(fx.amp_fallback().is_none() && fx.clean_drive_fallback().is_none());
        fx = chain(AmpCabinet::Twin, 0.5);
        fx.firmware_fx.amp = false;
        assert!(fx.amp_fallback().is_none());
    }

    #[test]
    fn no_type_and_drive_reaches_full_scale() {
        for kind in 1..=6u8 {
            for drive in [0.0, 0.05, 0.5, 1.0] {
                let st = FallbackDrive::amp(kind, drive).unwrap();
                assert!(st.ceiling <= 1.0 && st.gain.is_finite());
                for x in [-8.0f32, -1.0, 0.0, 0.4, 8.0] {
                    let [y, _] = st.apply([x, x]);
                    assert!(
                        soft_limit(y).abs() <= LIMIT_CEILING,
                        "{kind} {drive} {x}: {y}"
                    );
                }
            }
        }
        assert!(FallbackDrive::amp(0, 0.5).is_none() && FallbackDrive::amp(7, 0.5).is_none());
        assert_eq!(soft_limit(0.5), 0.5);
        assert_eq!(soft_limit(-0.7), -0.7);
    }

    #[test]
    fn the_clean_drive_at_zero_is_the_input() {
        assert_eq!(FallbackDrive::clean(0.0).apply([1.5, -0.3]), [1.5, -0.3]);
    }
}

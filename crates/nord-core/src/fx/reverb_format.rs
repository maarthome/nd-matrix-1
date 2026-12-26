//! The firmware program reverb in one of its two register formats: `f32` (the engine default,
//! `FirmwareFx::reverb_f32`) or the DSP's 40 bits (`--legacy-reverb-f32`, word for word with the
//! DSP). Same routines and data flow; only the arithmetic differs
//! (`docs/research/reverb-f32-default.md`).

use super::{FwReverb, FwReverbF32, FwReverbMulti, FwReverbMultiF32, LayerFxChain};

/// Runs `$body` on the instance of either format.
macro_rules! either {
    ($self:expr, $r:ident => $body:expr) => {
        match $self {
            Self::F32($r) => $body,
            Self::E40($r) => $body,
        }
    };
}

/// The Spring reverb (`kRvbType` 0 and 1).
#[derive(Clone, Debug)]
pub(super) enum SpringReverb {
    F32(Box<FwReverbF32>),
    E40(Box<FwReverb>),
}

impl SpringReverb {
    /// Builds the instance of one format (allocates).
    pub fn new(f32_format: bool, rvb_type: usize) -> Self {
        if f32_format {
            Self::F32(Box::new(FwReverbF32::new(rvb_type)))
        } else {
            Self::E40(Box::new(FwReverb::new(rvb_type)))
        }
    }

    pub fn is_f32(&self) -> bool {
        matches!(self, Self::F32(_))
    }

    pub fn rvb_type(&self) -> usize {
        either!(self, r => r.rvb_type())
    }

    pub fn set_type(&mut self, rvb_type: usize) {
        either!(self, r => r.set_type(rvb_type))
    }

    pub fn color(&self) -> usize {
        either!(self, r => r.color())
    }

    pub fn set_color(&mut self, color: usize) {
        either!(self, r => {
            r.set_color(color);
        })
    }

    pub fn is_fresh(&self) -> bool {
        either!(self, r => r.is_fresh())
    }

    pub fn set_amount(&mut self, ui: f32, settle: bool) {
        either!(self, r => r.set_amount(ui, settle))
    }

    #[inline]
    pub fn process_frame(&mut self, x: [f32; 2]) -> [f32; 2] {
        either!(self, r => r.process_frame(x))
    }
}

/// The multi-tap reverb (`kRvbType` 2..11).
#[derive(Clone, Debug)]
pub(super) enum MultiReverb {
    F32(Box<FwReverbMultiF32>),
    E40(Box<FwReverbMulti>),
}

impl MultiReverb {
    /// Builds the instance of one format (allocates); `None` for a type the port does not cover.
    pub fn new(f32_format: bool, rvb_type: usize) -> Option<Self> {
        if f32_format {
            FwReverbMultiF32::new(rvb_type).map(|r| Self::F32(Box::new(r)))
        } else {
            FwReverbMulti::new(rvb_type).map(|r| Self::E40(Box::new(r)))
        }
    }

    pub fn is_f32(&self) -> bool {
        matches!(self, Self::F32(_))
    }

    pub fn rvb_type(&self) -> usize {
        either!(self, r => r.rvb_type())
    }

    pub fn set_type(&mut self, rvb_type: usize) {
        either!(self, r => {
            r.set_type(rvb_type);
        })
    }

    pub fn color(&self) -> usize {
        either!(self, r => r.color())
    }

    pub fn set_color(&mut self, color: usize) {
        either!(self, r => {
            r.set_color(color);
        })
    }

    pub fn set_signed_bounds(&mut self, on: bool) {
        either!(self, r => r.set_signed_bounds(on))
    }

    pub fn set_ring_words(&mut self, on: bool) {
        either!(self, r => r.set_ring_words(on))
    }

    pub fn is_fresh(&self) -> bool {
        either!(self, r => r.is_fresh())
    }

    pub fn set_amount(&mut self, ui: f32, settle: bool) {
        either!(self, r => r.set_amount(ui, settle))
    }

    #[inline]
    pub fn process_frame(&mut self, x: [f32; 2]) -> [f32; 2] {
        either!(self, r => r.process_frame(x))
    }
}

impl LayerFxChain {
    /// Sets the register format of the program reverb and rebuilds reverbs already allocated in
    /// the other one. Allocates: call it where options are applied, not on the audio thread.
    pub(crate) fn set_reverb_format(&mut self, f32_format: bool) {
        self.firmware_fx.reverb_f32 = f32_format;
        if let Some(r) = &mut self.fw_reverb {
            if r.is_f32() != f32_format {
                *r = SpringReverb::new(f32_format, r.rvb_type());
            }
        }
        if let Some(r) = &mut self.fw_reverb_multi {
            if r.is_f32() != f32_format {
                if let Some(new) = MultiReverb::new(f32_format, r.rvb_type()) {
                    *r = new;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fx::{ReverbColor, ReverbModel};

    fn chain(model: ReverbModel, f32_format: bool) -> LayerFxChain {
        let mut c = LayerFxChain::new(48_000.0);
        c.reverb_model = model;
        c.reverb_mix = 0.5;
        c.set_reverb_format(f32_format);
        c
    }

    fn formats(c: &LayerFxChain) -> [Option<bool>; 2] {
        [
            c.fw_reverb.as_ref().map(SpringReverb::is_f32),
            c.fw_reverb_multi.as_ref().map(MultiReverb::is_f32),
        ]
    }

    #[test]
    fn reserved_reverbs_follow_a_later_format_change() {
        let mut c = chain(ReverbModel::Hall, true);
        c.reserve_firmware_stages();
        assert_eq!(formats(&c), [Some(true); 2]);
        c.set_reverb_format(false);
        assert_eq!(formats(&c), [Some(false); 2]);
        c.process_frame([0.1; 2]);
        assert_eq!(formats(&c), [Some(false); 2], "no rebuild while rendering");
    }

    /// Frames of a noise burst and then silence through a chain's reverb stage.
    fn render(c: &mut LayerFxChain, burst: usize, frames: usize) -> Vec<[f32; 2]> {
        let mut seed = 0x1234_5678u32;
        (0..frames)
            .map(|n| {
                let x = if n < burst {
                    seed ^= seed << 13;
                    seed ^= seed >> 17;
                    seed ^= seed << 5;
                    (seed as i32 as f32) * 2e-10
                } else {
                    0.0
                };
                c.process_reverb_frame([x, x])
            })
            .collect()
    }

    fn peak(y: &[[f32; 2]]) -> f32 {
        y.iter().flatten().fold(0.0f32, |m, v| m.max(v.abs()))
    }

    /// Single precision rounds to nearest where the 40 bit store truncates, which can keep a
    /// recursion alive: every type and colour must still die in silence, and stay close to the
    /// 40 bit path while it sounds.
    #[test]
    fn every_type_and_colour_dies_in_f32_and_follows_the_40_bit_path() {
        let models = [
            ReverbModel::Spring,
            ReverbModel::Booth,
            ReverbModel::Room,
            ReverbModel::Stage,
            ReverbModel::Hall,
            ReverbModel::Cathedral,
        ];
        let colours = [ReverbColor::Normal, ReverbColor::Dark, ReverbColor::Bright];
        for model in models {
            for colour in colours {
                for variation in [false, true] {
                    let make = |f32_format| {
                        let mut c = chain(model, f32_format);
                        c.reverb_color = colour;
                        c.reverb_variation = variation;
                        c
                    };
                    let (mut fast, mut exact) = (make(true), make(false));
                    let a = render(&mut fast, 4_800, 48_000);
                    let b = render(&mut exact, 4_800, 48_000);
                    let worst = a
                        .iter()
                        .zip(&b)
                        .flat_map(|(x, y)| [x[0] - y[0], x[1] - y[1]])
                        .fold(0.0f32, |m, v| m.max(v.abs()));
                    let what = format!("{model:?} {colour:?} {variation}");
                    assert!(worst < peak(&b) * 1e-3, "{what}: {worst} of {}", peak(&b));
                    // 30 s of silence, then one second to judge against the 40 bit tail (the
                    // Spring variations are still ringing near -174 dBFS there in both)
                    render(&mut fast, 0, 30 * 48_000);
                    render(&mut exact, 0, 30 * 48_000);
                    let tail = peak(&render(&mut fast, 0, 48_000));
                    let want = peak(&render(&mut exact, 0, 48_000));
                    assert!(
                        tail <= 2.0 * want + 1e-30,
                        "{what}: tail {tail}, 40 bit {want}"
                    );
                }
            }
        }
    }
}

//! `SynthLayer::fw_lfo_gen`: the firmware's LFO wave routines, one-pole smoother, S&H generator
//! and Master Clock divisions. Spec: `docs/specs/synth-engine.md` section 4.10; evidence
//! `docs/research/synth-lfo-law.md`, probe `tools/synth_lfo_law.py`.

use super::gain_dezip::SY_FRAME_RATE_HZ;
use super::{LfoShape, SynthLayer};
use std::f32::consts::TAU;

/// VERIFIED: S&H multiplier and increment of the PNO core 1 pass, the noise stage's generator.
const SH_MULT: u32 = 0x0BB3_8435;
const SH_INC: u32 = 0x3619_636B;
/// VERIFIED (image words `DM(0xB0110)`, `DM(0xB0112)`, `DM(0xB0114)`): the S&H state of the three
/// layers before their first draw.
pub const SH_SEEDS: [u32; 3] = [0x1267, 0xA206_5728, 0xB96D_5F92];
/// VERIFIED (image word, record word 4 of the ORG core 2 LFO pass): the smoothing coefficient.
const SMOOTH_COEF: u32 = 0x3F7D_A3C2;
/// The LFO pass runs once per two SY frames, the rate the displayed free-running Hz values
/// reproduce with the ARM's increment words.
const PASS_RATE_HZ: f32 = SY_FRAME_RATE_HZ / 2.0;
/// VERIFIED: Master Clock phase multiplier of the 17 divisions `4/1` to `1/64`
/// (`tools/synth_lfo_law.py clock`, all 128 stored rate values).
const CLOCK_MULTIPLIERS: [u16; 17] = [
    2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64, 96, 128, 192, 256, 384, 512,
];

/// Generator state of one layer's LFO.
#[derive(Debug, Clone, Copy)]
pub(super) struct FwLfoState {
    sh: u32,
    last_phase: f32,
    smoothed: f32,
}

impl Default for FwLfoState {
    fn default() -> Self {
        Self {
            sh: SH_SEEDS[0],
            // above any phase, so the first sample draws, as the first pass does
            last_phase: 1.0,
            smoothed: 0.0,
        }
    }
}

/// The wave of a phase `t` in cycles `0..1` and an S&H state, before smoothing. VERIFIED against
/// the five routines `0x12538C..0x1253BA` of ORG core 2.
#[inline]
fn wave(shape: LfoShape, t: f32, sh: u32) -> f32 {
    match shape {
        // `2 |signed(phase + 1/4)| - 1`: starts at zero and rises
        LfoShape::Triangle => 2.0 * (2.0 * (t + 0.75).fract() - 1.0).abs() - 1.0,
        LfoShape::SawDown => 1.0 - 2.0 * t,
        LfoShape::Saw => 2.0 * t - 1.0,
        LfoShape::Square => {
            if t < 0.5 {
                1.0
            } else {
                -1.0
            }
        }
        LfoShape::SampleAndHold => sh as i32 as f32 * (1.0 / 2_147_483_648.0),
    }
}

/// The division `0..=16` of a stored rate value `0..=127` while Master Clock sync is on.
#[inline]
pub fn clock_bin(raw: u8) -> u8 {
    (17 * u32::from(raw.min(127)) / 128) as u8
}

/// LFO rate in Hz of a Master Clock division at `bpm`: `32 / M` quarter-note beats per cycle.
#[inline]
pub fn clock_hz(bin: u8, bpm: f32) -> f32 {
    let m = CLOCK_MULTIPLIERS[usize::from(bin).min(CLOCK_MULTIPLIERS.len() - 1)];
    bpm * f32::from(m) / (60.0 * 32.0)
}

impl SynthLayer {
    /// This layer with the firmware's S&H seed of layer `index` (`0..3`).
    pub fn with_fw_lfo_seed(mut self, index: usize) -> Self {
        self.fw_lfo_state.sh = SH_SEEDS[index % SH_SEEDS.len()];
        self
    }

    /// Takes over the generator state of the layer this one replaces.
    pub fn keep_fw_lfo_state(&mut self, old: &Self) {
        self.fw_lfo_state = old.fw_lfo_state;
    }

    /// The smoothed LFO value of this sample from the advanced `lfo_phase`.
    #[inline]
    pub(super) fn fw_lfo_value(&mut self, inv_fs: f32) -> f32 {
        let t = self.lfo_phase / TAU;
        let state = &mut self.fw_lfo_state;
        if t < state.last_phase {
            state.sh = state.sh.wrapping_mul(SH_MULT).wrapping_add(SH_INC);
        }
        state.last_phase = t;
        let x = wave(self.lfo_shape, t, state.sh);
        let coef = f32::from_bits(SMOOTH_COEF).powf(PASS_RATE_HZ * inv_fs);
        state.smoothed = x + coef * (state.smoothed - x);
        state.smoothed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn waves_follow_the_firmware_phases() {
        let at = |shape, t| wave(shape, t, 0);
        for (t, tri) in [(0.0, 0.0), (0.25, 1.0), (0.5, 0.0), (0.75, -1.0)] {
            assert!(close(at(LfoShape::Triangle, t), tri), "{t}");
        }
        assert_eq!(
            (at(LfoShape::SawDown, 0.0), at(LfoShape::Saw, 0.0)),
            (1.0, -1.0)
        );
        assert_eq!(
            (at(LfoShape::Square, 0.1), at(LfoShape::Square, 0.6)),
            (1.0, -1.0)
        );
        assert_eq!(wave(LfoShape::SampleAndHold, 0.3, 0x4000_0000), 0.5);
        assert_eq!(wave(LfoShape::SampleAndHold, 0.3, 0x8000_0000), -1.0);
    }

    #[test]
    fn the_divisions_run_from_four_bars_to_a_sixty_fourth() {
        assert_eq!(
            [0, 7, 8, 64, 127].map(clock_bin),
            [0, 0, 1, 8, 16],
            "17 equal bins"
        );
        // 120 BPM: 4/1 is 16 beats, 1/4 one beat, 1/64 a sixteenth of a beat
        assert!(close(clock_hz(0, 120.0), 0.125));
        assert!(close(clock_hz(8, 120.0), 2.0));
        assert!(close(clock_hz(9, 120.0), 3.0));
        assert!(close(clock_hz(16, 120.0), 32.0));
    }

    #[test]
    fn s_and_h_draws_once_per_cycle_from_the_layer_seed() {
        let mut s = SynthLayer::new(48_000.0);
        s.lfo_shape = LfoShape::SampleAndHold;
        s = s.with_fw_lfo_seed(1);
        let draw = |x: u32| x.wrapping_mul(SH_MULT).wrapping_add(SH_INC);
        for (phase, state) in [
            (0.1, draw(SH_SEEDS[1])),
            (3.0, draw(SH_SEEDS[1])),
            (0.2, draw(draw(SH_SEEDS[1]))),
        ] {
            s.lfo_phase = phase;
            s.fw_lfo_value(1.0 / 48_000.0);
            assert_eq!(s.fw_lfo_state.sh, state, "{phase}");
        }
    }

    #[test]
    fn a_synced_program_runs_its_division_only_with_the_switch() {
        let mut s = SynthLayer::new(48_000.0);
        s.lfo_rate_hz = 5.0;
        s.lfo_clock_bin = Some(8);
        s.perf.master_bpm = 90.0;
        assert_eq!(s.lfo_hz(), 5.0);
        s.fw_lfo_gen = true;
        assert!(close(s.lfo_hz(), 1.5), "one cycle per beat: {}", s.lfo_hz());
        // the host control still wins
        s.perf.lfo_clock_sync = true;
        assert!(close(s.lfo_hz(), 90.0 / 30.0));
    }

    #[test]
    fn a_new_layer_keeps_the_engine_wave_until_switched() {
        let render = |on: bool| {
            let mut s = SynthLayer::new(48_000.0);
            assert!(!s.fw_lfo_gen);
            s.fw_lfo_gen = on;
            s.lfo_dest = crate::synth::LfoDestination::FilterCutoff;
            s.lfo_amount = 1.0;
            s.lfo_rate_hz = 7.0;
            s.note_on(48, 100);
            (0..4_800).map(|_| s.render_frame()[0]).collect::<Vec<_>>()
        };
        assert_ne!(render(true), render(false));
    }

    #[test]
    fn the_smoother_has_the_pass_time_constant() {
        let mut s = SynthLayer::new(48_000.0);
        s.lfo_shape = LfoShape::Square;
        s.lfo_phase = 0.1;
        // the passes of one second-hundredth at 48 kHz
        let y = (0..480).fold(0.0, |_, _| s.fw_lfo_value(1.0 / 48_000.0));
        let passes = 0.01 * PASS_RATE_HZ;
        let want = 1.0 - f32::from_bits(SMOOTH_COEF).powf(passes);
        assert!((y - want).abs() < 1e-3, "{y} {want}");
        assert!(y > 0.8 && y < 0.9, "about two time constants: {y}");
    }
}

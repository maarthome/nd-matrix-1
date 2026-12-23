//! `SynthLayer::osc_ctrl_env_fw_velocity`: the oscillator envelope velocity under Osc Ctrl.

use super::fw_velocity::{filter_factor, key_byte};
use super::*;
use crate::render_opts::FirmwareOptions;

fn render(midi_velocity: u8, set: impl Fn(&mut SynthLayer)) -> Vec<f32> {
    let mut s = SynthLayer::new(48_000.0);
    s.osc_mode = SynthOscMode::Wavetable;
    s.wavetable_index = 3;
    s.wavetable_position = 0.1;
    // With the fixed Osc Ctrl of D1314 a wavetable ignores the oscillator envelope altogether.
    s.osc_ctrl_fixed = false;
    // the whole firmware law would replace the depth this file measures
    s.fw_osc_ctrl = false;
    s.osc_ctrl_env_fw_velocity = false;
    s.osc_env_amount = 0.8;
    s.osc_env_velocity = true;
    // The amp velocity is off so only the envelope depth follows the key.
    s.amp_velocity = 0.0;
    set(&mut s);
    s.note_on(48, midi_velocity);
    (0..4_800).map(|_| s.render_frame()[0]).collect()
}

#[test]
fn a_new_layer_has_the_firmware_factor() {
    assert!(SynthLayer::new(48_000.0).osc_ctrl_env_fw_velocity);
}

#[test]
fn the_firmware_factor_replaces_the_linear_velocity() {
    let vel = 64;
    let factor = filter_factor(key_byte(f32::from(vel) / 127.0));
    assert!((factor - f32::from(vel) / 127.0).abs() > 0.1, "{factor}");
    let got = render(vel, |s| s.osc_ctrl_env_fw_velocity = true);
    // The same depth written as an amount, with the velocity bit off.
    let want = render(vel, |s| {
        s.osc_env_velocity = false;
        s.osc_env_amount = 0.8 * factor;
    });
    assert_eq!(got, want);
    assert_ne!(got, render(vel, |_| {}));
}

#[test]
fn the_switch_needs_the_velocity_bit_and_leaves_env_to_pitch_alone() {
    let off = |s: &mut SynthLayer| s.osc_env_velocity = false;
    assert_eq!(
        render(40, off),
        render(40, |s| {
            off(s);
            s.osc_ctrl_env_fw_velocity = true;
        })
    );
    let pitch = |s: &mut SynthLayer| s.osc_env_to_pitch = true;
    assert_eq!(
        render(40, pitch),
        render(40, |s| {
            pitch(s);
            s.osc_ctrl_env_fw_velocity = true;
        })
    );
}

#[test]
fn the_switch_is_on_by_default_and_reaches_every_synth_layer() {
    assert!(FirmwareOptions::default().synth_osc_ctrl_env_velocity);
    assert!(FirmwareOptions::firmware_all().synth_osc_ctrl_env_velocity);
    assert!(!FirmwareOptions::legacy_all().synth_osc_ctrl_env_velocity);
    let o = FirmwareOptions::from_args(&["--synth-osc-ctrl-env-velocity".to_string()]).unwrap();
    let mut engine = crate::engine::Stage4Engine::new(48_000.0);
    o.apply_to(&mut engine);
    for layer in [&engine.synth_a, &engine.synth_b, &engine.synth_c] {
        assert!(layer.osc_ctrl_env_fw_velocity);
    }
}

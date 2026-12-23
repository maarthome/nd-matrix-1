use super::*;
use crate::piano::PianoLayer;

const FS: f32 = 48_000.0;

fn render(model: &mut PedalNoise, frames: usize) -> Vec<[f32; 3]> {
    (0..frames).map(|_| model.next_frame()).collect()
}

fn energy(x: &[[f32; 3]]) -> f32 {
    x.iter().map(|f| f[0] * f[0] + f[1] * f[1]).sum()
}

#[test]
fn a_press_is_stereo_bounded_and_dies_away() {
    let mut m = PedalNoise::new(FS, 11);
    m.observe_damper(127);
    m.damper(true);
    let out = render(&mut m, 48_000);
    assert!(out.iter().flatten().all(|x| x.is_finite() && x.abs() < 0.5));
    assert!(energy(&out[..9600]) > 1e-4);
    assert!(out.iter().any(|f| (f[0] - f[1]).abs() > 1e-4));
    assert!(out.iter().any(|f| f[2].abs() > 1e-5));
    render(&mut m, 48_000 * 5);
    assert_eq!(energy(&render(&mut m, 4800)), 0.0);
}

#[test]
fn same_seed_same_audio_and_each_press_varies() {
    let press = |m: &mut PedalNoise| {
        m.damper(true);
        let a = render(m, 24_000);
        m.damper(false);
        render(m, 48_000 * 5);
        a
    };
    let (mut a, mut b) = (PedalNoise::new(FS, 4), PedalNoise::new(FS, 4));
    let first = press(&mut a);
    assert_eq!(first, press(&mut b));
    assert_ne!(first, press(&mut a));
}

#[test]
fn releasing_the_pedal_ends_the_rumble() {
    let rumble_after = |release: bool| {
        let mut m = PedalNoise::new(FS, 2);
        m.damper(true);
        render(&mut m, 48_000);
        if release {
            m.damper(false);
        }
        render(&mut m, 14_400);
        m.rumble
    };
    assert!(rumble_after(false) > 0.0);
    assert!(rumble_after(true) < 0.05 * rumble_after(false));
}

#[test]
fn layer_switch_is_off_by_default_and_changes_the_sound_when_on() {
    let run = |modelled: bool| {
        let mut p = PianoLayer::new(FS);
        p.modeled_pedal_noise = modelled;
        p.set_damper_pedal(true, 127);
        let mut out: Vec<[f32; 2]> = (0..9600).map(|_| p.render_frame()).collect();
        p.set_soft_pedal(true, 127);
        p.set_sostenuto_pedal(true, 127);
        p.set_damper_pedal(false, 0);
        out.extend((0..9600).map(|_| p.render_frame()));
        out
    };
    assert!(!PianoLayer::new(FS).modeled_pedal_noise);
    let (old, new) = (run(false), run(true));
    assert!(new.iter().any(|f| f[0] != f[1]));
    assert!(old.iter().zip(&new).any(|(a, b)| a != b));
    assert_eq!(new, run(true));
}

#[test]
fn pedal_noise_off_silences_the_model_too() {
    let mut p = PianoLayer::new(FS);
    p.modeled_pedal_noise = true;
    p.pedal_noise_enabled = false;
    p.string_resonance_enabled = false;
    p.set_damper_pedal(true, 127);
    assert!((0..4800).all(|_| p.render_frame() == [0.0, 0.0]));
}

/// The default CC64 law drops intermediate values; the speed must still see them.
#[test]
fn a_slow_midi_ramp_reaches_the_speed_through_the_engine() {
    use crate::engine::{PedalSource, Stage4Engine};
    let rumble = |ramp: &[u8]| {
        let mut e = Box::new(Stage4Engine::new(FS));
        assert!(e.firmware_cc64);
        e.piano_a.modeled_pedal_noise = true;
        for &value in ramp {
            e.set_sustain_cc(PedalSource::Global, value);
            (0..2400).for_each(|_| {
                e.piano_a.render_frame();
            });
        }
        e.set_sustain_cc(PedalSource::Global, 127);
        assert!(e.piano_a.damper_pedal_down);
        e.piano_a.pedal_model.rumble
    };
    let fast = rumble(&[]);
    let slow = rumble(&[10, 25, 40, 55, 70, 85, 100]);
    assert!(slow < 0.7 * fast, "slow {slow} fast {fast}");
}

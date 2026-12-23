//! The arpeggiator and Gate mode across KB Hold and a Layer Scene switch, as the booted firmware
//! behaves (`docs/research/arp-hold-scene.md`, `tools/arm_arp_hold_scene.py`).

use super::*;
use crate::midi::MidiEvent;
use crate::morph::LayerId;
use crate::synth::ArpMode;

const CHORD: [u8; 3] = [60, 64, 67];

/// Synth A alone in scene I, synth B alone in scene II, both with the same arpeggiator mode.
fn engine(mode: ArpMode, hold: bool) -> Stage4Engine {
    let mut e = Stage4Engine::new(48_000.0);
    e.scene.scene_1_mask = 1 << LayerId::SynthA as u8;
    e.scene.scene_2_mask = 1 << LayerId::SynthB as u8;
    for synth in [&mut e.synth_a, &mut e.synth_b] {
        synth.arp_mode = mode;
        synth.arp_rate_bpm = 480.0;
        synth.perf.kb_hold = hold;
    }
    e
}

fn press(e: &mut Stage4Engine, note: u8) {
    e.handle_midi(MidiEvent::NoteOn {
        channel: 0,
        note,
        velocity: 100,
    });
}

fn release(e: &mut Stage4Engine, note: u8) {
    e.handle_midi(MidiEvent::NoteOff {
        channel: 0,
        note,
        velocity: 0,
    });
}

/// Renders half a second and tells whether synth A opened a voice in it.
fn a_plays(e: &mut Stage4Engine) -> bool {
    let mut played = false;
    for _ in 0..24_000 {
        e.render_frame();
        played |= e.synth_a.gated_voices() > 0;
    }
    played
}

#[test]
fn a_layer_the_scene_turns_off_keeps_its_latched_chord_and_takes_no_new_key() {
    let mut e = engine(ArpMode::Up, true);
    CHORD.iter().for_each(|&n| press(&mut e, n));
    CHORD.iter().for_each(|&n| release(&mut e, n));
    e.scene.scene_2_active = true;
    assert!(a_plays(&mut e), "the arpeggio runs on");
    press(&mut e, 72);
    assert_eq!(e.synth_a.held_notes(), CHORD);
    assert_eq!(e.synth_b.held_notes(), [72]);
    e.scene.scene_2_active = false;
    assert!(a_plays(&mut e));
    assert_eq!(e.synth_a.held_notes(), CHORD);
}

#[test]
fn a_layer_the_scene_turns_on_does_not_pick_up_keys_already_down() {
    for hold in [false, true] {
        let mut e = engine(ArpMode::Up, hold);
        CHORD.iter().for_each(|&n| press(&mut e, n));
        e.scene.scene_2_active = true;
        e.render_frame();
        assert_eq!(e.synth_b.held_notes(), [0u8; 0], "hold {hold}");
        assert_eq!(e.synth_a.held_notes(), CHORD);
    }
}

#[test]
fn keys_released_while_the_layer_is_off_stop_its_arpeggio() {
    let mut e = engine(ArpMode::Up, false);
    CHORD.iter().for_each(|&n| press(&mut e, n));
    e.scene.scene_2_active = true;
    CHORD.iter().for_each(|&n| release(&mut e, n));
    e.render_frame();
    assert_eq!(e.synth_a.held_notes(), [0u8; 0]);
    e.scene.scene_2_active = false;
    // The note that was sounding ends; no new step starts.
    a_plays(&mut e);
    assert!(!a_plays(&mut e));
}

#[test]
fn gate_mode_keeps_its_one_latched_chord_across_scenes() {
    let mut e = engine(ArpMode::Gate, true);
    CHORD.iter().for_each(|&n| press(&mut e, n));
    CHORD.iter().for_each(|&n| release(&mut e, n));
    // Each window is 0.5 s, four steps at 480 BPM. A voice that any step or scene switch had
    // restarted would be younger than the time rendered since the key press.
    for (window, scene_2) in [false, true, false].into_iter().enumerate() {
        e.scene.scene_2_active = scene_2;
        assert!(a_plays(&mut e));
        let ages = e.synth_a.gated_voice_ages();
        assert_eq!(ages.len(), 3, "no extra voice");
        let rendered = 0.5 * (window + 1) as f32;
        assert!(
            ages.iter().all(|&age| age > rendered - 0.01),
            "retrigger: ages {ages:?} after {rendered} s"
        );
    }
}

#[test]
fn hold_switched_off_drops_only_the_keys_no_longer_down() {
    let mut e = engine(ArpMode::Up, true);
    CHORD.iter().for_each(|&n| press(&mut e, n));
    release(&mut e, 60);
    assert_eq!(e.synth_a.held_notes(), CHORD, "a partial release latches");
    e.synth_a.perf.kb_hold = false;
    e.render_frame();
    assert_eq!(e.synth_a.held_notes(), [64, 67]);
}

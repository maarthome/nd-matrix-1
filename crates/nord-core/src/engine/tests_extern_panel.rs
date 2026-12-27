//! Extern layers as the panel drives them: rendering without a block start, the layer's power
//! button, program loads and Gate mode (manual OS v1.6x p.46-47, p.64).

use super::{drain, engine, note, MidiOut};
use crate::morph::LayerId;

const SYNTH_A: usize = LayerId::SynthA as usize;

#[test]
fn a_fader_move_is_sent_without_a_block_start() {
    // The standalone and the plugin render through `render_frames`, never `process_block`.
    let mut e = engine();
    e.render_frames(8, |_, _| {});
    assert!(drain(&mut e).is_empty(), "the first value is only recorded");
    e.layer_levels[SYNTH_A].base = 0.5;
    e.render_frames(8, |_, _| {});
    assert_eq!(drain(&mut e), vec![MidiOut::control_change(12, 7, 64)]);
    e.layer_levels[SYNTH_A].base = 1.0;
    e.render_frame();
    assert_eq!(drain(&mut e), vec![MidiOut::control_change(12, 7, 127)]);
}

#[test]
fn a_program_load_sends_the_volume_only_with_send_on_load() {
    let mut program = crate::cbin::ProgramDecoded::default();
    program.synth.layer_a.level = 0.25;
    for send_on_load in [false, true] {
        let mut e = engine();
        e.extern_out.layers[0].send_on_load = send_on_load;
        e.render_frame();
        e.apply_program(&program);
        e.render_frame();
        let volumes = drain(&mut e)
            .iter()
            .filter(|m| m.status == 0xBC && m.data1 == 7)
            .count();
        assert_eq!(volumes, usize::from(send_on_load), "{send_on_load}");
        e.layer_levels[SYNTH_A].base = 1.0;
        e.render_frame();
        assert_eq!(drain(&mut e), vec![MidiOut::control_change(12, 7, 127)]);
    }
}

#[test]
fn a_powered_off_extern_layer_sends_no_note() {
    let mut e = engine();
    e.scene.scene_1_mask &= !(1 << SYNTH_A);
    note(&mut e, true, 60);
    assert!(drain(&mut e).is_empty());
}

#[test]
fn gate_mode_does_not_change_what_an_extern_layer_sends() {
    let mut e = engine();
    e.set_extern_arp(true);
    e.synth_a.arp_mode = crate::synth::ArpMode::Gate;
    note(&mut e, true, 60);
    e.render_frames(48_000, |_, _| {});
    note(&mut e, false, 60);
    e.render_frames(64, |_, _| {});
    assert_eq!(
        drain(&mut e),
        vec![MidiOut::note_on(12, 60, 90), MidiOut::note_off(12, 60)]
    );
}

#[test]
fn the_panel_octave_shift_moves_extern_notes_only_when_opted_in() {
    let parse = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        crate::render_opts::FirmwareOptions::from_args(&args).unwrap()
    };
    let on = parse(&["--extern-octave-shift"]);
    assert!(on.summary().contains("extern-octave-shift"));
    for (options, sent) in [(parse(&[]), 60), (on, 72)] {
        let mut e = engine();
        options.apply_exact(&mut e);
        e.synth_a.octave_offset = 1;
        note(&mut e, true, 60);
        e.synth_a.octave_offset = -1;
        note(&mut e, false, 60);
        assert_eq!(
            drain(&mut e),
            vec![MidiOut::note_on(12, sent, 90), MidiOut::note_off(12, sent)]
        );
    }
}

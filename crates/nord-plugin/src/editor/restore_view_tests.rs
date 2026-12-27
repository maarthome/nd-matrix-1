//! Issue #1779: a reopened project played its sound while the editor showed the defaults.

use super::draw::{draw_editor, EditorState};
use super::index::ParamIndex;
use super::library_sync::show_saved_sound;
use super::notes::note_queue;
use super::write::{ParamWrite, ParamWriter};
use crate::library_off_tests::{block, initialize};
use crate::loader::LoadJob;
use crate::NdMatrix1Plugin;
use nih_plug::prelude::*;
use nih_plug_egui::{egui, EguiState};
use nord_core::cbin::{CbinFile, ProgramDecoded};
use std::sync::Arc;

fn program() -> Box<ProgramDecoded> {
    let mut prog = ProgramDecoded::default();
    prog.organ.layer_a_level = 0.3;
    prog.organ.drawbars_a = [1, 2, 3, 4, 5, 6, 7, 8, 0];
    prog.organ.fx.eq_bass_db = 6.0;
    prog.synth.layer_a.enabled = true;
    prog.synth.layer_a.filter_cutoff_hz = 900.0;
    // Through a file, as the library opens programs.
    let bytes = prog.to_cbin_file(0, 0).unwrap().to_bytes();
    let mut filed = CbinFile::parse(&bytes).unwrap().decode_program().unwrap();
    filed.name = "DarkFloydWah".into();
    Box::new(filed)
}

fn plugin() -> NdMatrix1Plugin {
    NdMatrix1Plugin {
        library_source: crate::auto_library::LibrarySource::None,
        ..Default::default()
    }
}

/// The editor as `create_with_meter` builds it, before the host restores anything.
fn editor(p: &NdMatrix1Plugin) -> EditorState {
    let index = Arc::new(ParamIndex::new(p.params.as_ref()).with_program_hold(p.params.clone()));
    let (notes, rx) = note_queue(64);
    std::mem::forget(rx);
    EditorState::with_library(index, notes, p.load_tx.clone(), Default::default(), None)
}

/// Counts the parameter writes of a frame.
struct Writes<'a>(&'a mut usize);

impl ParamWriter for Writes<'_> {
    fn write(&mut self, _write: &ParamWrite) -> bool {
        *self.0 += 1;
        true
    }
}

/// One frame of the window; returns how many parameters the editor wrote.
fn frame(ctx: &egui::Context, st: &mut EditorState, p: &NdMatrix1Plugin) -> usize {
    let mut writes = 0;
    let egui_state = EguiState::from_size(1280, 820);
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        show_saved_sound(st, &p.params);
        draw_editor(ctx, &egui_state, st, Writes(&mut writes));
    });
    writes
}

#[test]
fn a_reopened_project_shows_the_sound_it_plays() {
    let mut a = plugin();
    initialize(&mut a);
    a.load_tx.push(LoadJob::Program(program())).unwrap();
    block(&mut a);
    let blob = a.params.serialize_fields();

    let mut b = plugin();
    let mut st = editor(&b);
    let ctx = egui::Context::default();
    frame(&ctx, &mut st, &b);
    b.params.deserialize_fields(&blob);
    initialize(&mut b);
    block(&mut b);
    let mut writes = 0;
    for _ in 0..3 {
        writes += frame(&ctx, &mut st, &b);
        block(&mut b);
    }
    assert_eq!(st.panel.prog_title, "DarkFloydWah");
    assert_eq!(st.panel.organ_drawbars, [1, 2, 3, 4, 5, 6, 7, 8, 0]);
    assert!((st.panel.organ_a_level - 0.3).abs() < 0.01);
    assert_eq!(
        writes, 0,
        "showing a sound must not write the host's values"
    );
    assert_eq!(
        a.params.library_state.sound(),
        b.params.library_state.sound(),
        "nor change what the project saves"
    );

    // A window opened again later shows it too.
    let mut reopened = editor(&b);
    frame(&egui::Context::default(), &mut reopened, &b);
    assert_eq!(reopened.panel.prog_title, "DarkFloydWah");
}

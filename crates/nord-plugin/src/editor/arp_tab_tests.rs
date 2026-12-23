//! The Arp / Gate tab clicked inside real editor frames: the PRESET dial and a step write their
//! host parameters, and the dial reads `0` after the edit.

use super::dialog_tests::editor;
use super::draw::{draw_editor, EditorState, DEFAULT_SIZE};
use super::write::{ParamWrite, ParamWriter};
use nih_plug_egui::{egui, EguiState};
use nord_gui::modern_ui::state::SynthSubTab;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Default, Clone)]
struct Shared(Rc<RefCell<Vec<(String, f32)>>>);

impl ParamWriter for Shared {
    fn write(&mut self, w: &ParamWrite) -> bool {
        self.0.borrow_mut().push((w.host_id(), w.plain));
        true
    }
}

/// Every text drawn by one frame with `events`, with its rectangle.
fn frame(
    ctx: &egui::Context,
    st: &mut EditorState,
    writes: &Shared,
    events: Vec<egui::Event>,
) -> Vec<(String, egui::Rect)> {
    let egui_state = EguiState::from_size(DEFAULT_SIZE.0, DEFAULT_SIZE.1);
    let size = egui::vec2(DEFAULT_SIZE.0 as f32, DEFAULT_SIZE.1 as f32);
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
        events,
        ..Default::default()
    };
    let out = ctx.run(input, |ctx| {
        draw_editor(ctx, &egui_state, st, writes.clone())
    });
    out.shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(t) => {
                Some((t.galley.text().to_owned(), s.shape.visual_bounding_rect()))
            }
            _ => None,
        })
        .collect()
}

fn find(texts: &[(String, egui::Rect)], text: &str) -> egui::Rect {
    texts
        .iter()
        .find(|(t, _)| t == text)
        .unwrap_or_else(|| panic!("{text:?} is not drawn"))
        .1
}

fn click(ctx: &egui::Context, st: &mut EditorState, writes: &Shared, at: egui::Pos2) {
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    frame(ctx, st, writes, vec![egui::Event::PointerMoved(at)]);
    frame(ctx, st, writes, vec![button(true)]);
    frame(ctx, st, writes, vec![button(false)]);
}

#[test]
fn the_preset_dial_and_a_step_write_their_host_parameters() {
    let (mut st, _rx) = editor();
    st.modern.synth_sub_tab = SynthSubTab::ArpGate;
    let ctx = egui::Context::default();
    let writes = Shared::default();
    for _ in 0..4 {
        frame(&ctx, &mut st, &writes, Vec::new());
    }
    let texts = frame(&ctx, &mut st, &writes, Vec::new());
    let readout = find(&texts, "PRESET 0 (CUSTOM)");
    // The "+" on the readout's row, right of it.
    let plus = texts
        .iter()
        .filter(|(t, r)| {
            t == "+"
                && r.left() > readout.right()
                && (r.center().y - readout.center().y).abs() < 8.0
        })
        .map(|(_, r)| *r)
        .min_by(|a, b| a.left().total_cmp(&b.left()))
        .expect("the + of the PRESET dial");

    writes.0.borrow_mut().clear();
    click(&ctx, &mut st, &writes, plus.center());
    let has = |id: &str, v: f32| {
        writes
            .0
            .borrow()
            .iter()
            .any(|(i, p)| i == id && (p - v).abs() < 1e-6)
    };
    assert!(has("synthg_pat_preset_1", 1.0), "{:?}", writes.0.borrow());
    assert!(has("synthp_pat_custom_1", 0.0));

    // The first step of the grid, the row below the readout: E -> q.
    writes.0.borrow_mut().clear();
    let step = texts
        .iter()
        .filter(|(t, r)| t == "E" && r.top() > readout.bottom())
        .map(|(_, r)| *r)
        .min_by(|a, b| a.left().total_cmp(&b.left()))
        .expect("a step cell");
    click(&ctx, &mut st, &writes, step.center());
    let gate = writes.0.borrow().clone();
    assert!(
        gate.iter()
            .any(|(i, p)| i == "synthp_step_gate_1_1" && *p == 8.0),
        "{gate:?}"
    );
}

//! The editor on a 14 inch screen (issue #1779): at 85 % text size in the Tabs layout nothing is
//! laid out past the right edge of the view, and Settings stays reachable.
//!
//! This is the layout only. A host window smaller than the view it shows cuts the view off, and
//! no layout inside the view can see that.

use super::dialog_tests::editor;
use super::draw::{draw_editor, DEFAULT_SIZE};
use super::sink::test_support::Recorder;
use super::window_scale::scaled_window;
use nih_plug_egui::{egui, EguiState};
use nord_gui::modern_ui::{LayoutMode, SectionTab};

/// Window sizes in logical pixels: the default window after `A-` to 85 %, the editor area of the
/// report's screenshot, and the smallest window the resize handle gives.
/// EMPIRICAL: 1364 x 417 = the screenshot in issue #1779 comment 8128152159 at its 2x density.
const WINDOWS: [(u32, u32); 3] = [(1088, 697), (1364, 417), (720, 520)];
const SCALE: f32 = 0.85;

fn texts(shape: &egui::Shape, clip: egui::Rect, out: &mut Vec<(String, egui::Rect)>) {
    match shape {
        egui::Shape::Text(t) => {
            let rect = t.galley.rect.translate(t.pos.to_vec2());
            if clip.y_range().intersects(rect.y_range()) {
                out.push((t.galley.text().to_string(), rect));
            }
        }
        egui::Shape::Vec(v) => v.iter().for_each(|s| texts(s, clip, out)),
        _ => {}
    }
}

#[test]
fn at_85_percent_in_tabs_nothing_runs_past_the_right_edge() {
    assert_eq!(scaled_window((DEFAULT_SIZE, 1.0), SCALE), WINDOWS[0]);
    for (w, h) in WINDOWS {
        for tab in [
            SectionTab::Organ,
            SectionTab::Piano,
            SectionTab::Synth,
            SectionTab::Effects,
        ] {
            let (mut st, _rx) = editor();
            st.modern.layout = LayoutMode::Compact;
            st.modern.ui_scale = SCALE;
            st.modern.active_section_tab = tab;
            st.modern.setup_wizard_open = false;
            let ctx = egui::Context::default();
            let egui_state = EguiState::from_size(w, h);
            // What the window layer hands egui: the view in points at this text size.
            let size = egui::vec2(w as f32, h as f32) / SCALE;
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
            let mut out = egui::FullOutput::default();
            for _ in 0..4 {
                let input = egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                };
                out = ctx.run(input, |ctx| {
                    draw_editor(ctx, &egui_state, &mut st, Recorder::default())
                });
            }
            let mut found = Vec::new();
            for c in &out.shapes {
                texts(&c.shape, c.clip_rect, &mut found);
            }
            let outside: Vec<_> = found
                .iter()
                .filter(|(_, r)| r.right() > screen.right() + 0.5)
                .collect();
            assert!(outside.is_empty(), "{w}x{h} {tab:?}: {outside:?}");
            for label in ["LIVE", "TRANSP", "HIDE KEYS"] {
                assert!(
                    found.iter().any(|(t, _)| t == label),
                    "{w}x{h} {tab:?}: no {label}"
                );
            }
        }
    }
}

use super::*;
use crate::modern_ui::bays::{render_piano_bay, render_synth_bay};
use crate::modern_ui::ladders::LEVEL_LEDS;
use crate::modern_ui::state::ModernUiState;
use crate::modern_ui::theme::{ACCENT_PIANO, ACCENT_SYNTH};
use crate::panel::Stage4PanelState;
use egui::{Pos2, Shape};

fn flatten(shape: Shape, out: &mut Vec<Shape>) {
    match shape {
        Shape::Vec(v) => v.into_iter().for_each(|s| flatten(s, out)),
        s => out.push(s),
    }
}

/// `(lit, all)` segments of the ladders `width` wide that one frame of `bay` paints.
fn ladder(width: f32, accent: Color32, bay: impl Fn(&mut Ui)) -> (usize, usize) {
    let ctx = egui::Context::default();
    let raw = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(760.0, 700.0))),
        ..Default::default()
    };
    let out = ctx.run(raw, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| bay(ui));
    });
    let mut shapes = Vec::new();
    out.shapes
        .into_iter()
        .for_each(|s| flatten(s.shape, &mut shapes));
    let segments: Vec<bool> = shapes
        .iter()
        .filter_map(|s| match s {
            Shape::Rect(r)
                if (r.rect.width() - width).abs() < 0.01 && r.rect.height() < 20.0 =>
            {
                Some(r.fill == accent)
            }
            _ => None,
        })
        .collect();
    (segments.iter().filter(|l| **l).count(), segments.len())
}

#[test]
fn each_piano_layer_has_a_level_ladder() {
    let paint = |ui: &mut Ui| {
        let (audio, _rx) = AudioHandle::new();
        let mut state = Stage4PanelState::default();
        state.piano_a_active = true;
        state.piano_a_level = 1.0;
        state.piano_b_active = false;
        // A missing piano library replaces the strip with the load prompt.
        state.loaded_piano_name = Some("Grand".into());
        let mut modern = ModernUiState::new(true);
        render_piano_bay(
            ui,
            &mut state,
            &mut modern,
            &audio,
            &mut crate::library::BackupLibraryState::default(),
        );
    };
    assert_eq!(
        ladder(Lane::WIDE.width, ACCENT_PIANO, paint),
        (LEVEL_LEDS, 2 * LEVEL_LEDS)
    );
}

#[test]
fn each_synth_layer_has_a_level_ladder() {
    let paint = |ui: &mut Ui| {
        let (audio, _rx) = AudioHandle::new();
        let mut state = Stage4PanelState::default();
        state.synth_a_active = true;
        state.synth_a_level = 0.5;
        state.synth_b_active = true;
        state.synth_b_level = 1.0;
        state.synth_c_active = false;
        render_synth_bay(ui, &mut state, &mut ModernUiState::new(true), &audio);
    };
    assert_eq!(
        ladder(Lane::NARROW.width, ACCENT_SYNTH, paint),
        (6 + LEVEL_LEDS, 3 * LEVEL_LEDS)
    );
}

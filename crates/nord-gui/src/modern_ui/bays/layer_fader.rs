//! A layer level fader with its LED ladder (manual p.7, p.18) for the Piano and Synth strips. The
//! Organ strip paints its ladder in `organ_leds`, together with the AUX KB LED.

use crate::audio::AudioHandle;
use crate::modern_ui::ladders::{level_ladder, Lane};
use crate::modern_ui::widgets::vertical_fader;
use egui::{Color32, Rect, Ui, Vec2};

/// Fader height of a layer strip.
const HEIGHT: f32 = 142.0;

/// The fader of engine layer `layer` (`2..=3` Piano, `4..=6` Synth) and the ladder of the level
/// the engine plays (after Morph). `true` when the fader moved.
pub(super) fn layer_fader(
    ui: &mut Ui,
    audio: &AudioHandle,
    layer: usize,
    active: bool,
    level: &mut f32,
    (accent, lane): (Color32, Lane),
) -> bool {
    let top_left = ui.cursor().min;
    let moved = vertical_fader(ui, level, accent, HEIGHT);
    let width = crate::modern_ui::theme::tokens::FADER_WIDTH;
    let fader = Rect::from_min_size(top_left, Vec2::new(width, HEIGHT));
    let lit = audio
        .telemetry()
        .latest()
        .ladder_level(layer, *level, active);
    level_ladder(ui, fader, lit, accent, lane);
    moved
}

#[cfg(test)]
#[path = "layer_fader_tests.rs"]
mod tests;

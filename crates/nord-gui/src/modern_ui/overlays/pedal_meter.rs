//! The pedal diagram of the Pedal menu: one bar each for the Left, Middle and Right pedal that
//! fills as the pedal goes down (manual OS v1.6x p.60), read from the engine telemetry.

use crate::modern_ui::theme::{ACCENT_PIANO, TEXT_MUTED};
use egui::{CornerRadius, Sense, Stroke, Ui, Vec2};
use nord_core::engine::Telemetry;

/// ASSUMED drawing size in points; the hardware OLED layout is not reproduced.
const BAR: Vec2 = Vec2::new(14.0, 42.0);

/// Bar fill `0..=1` of `[left, middle, right]`; all up before the engine published anything.
fn fills(telemetry: Option<&Telemetry>) -> [f32; 3] {
    telemetry.map_or([0.0; 3], |t| {
        t.pedals.map(|p| f32::from(p) / f32::from(u8::MAX))
    })
}

pub(super) fn show(ui: &mut Ui, telemetry: Option<&Telemetry>) {
    ui.horizontal(|ui| {
        for (name, fill) in ["Left", "Mid", "Right"].into_iter().zip(fills(telemetry)) {
            ui.vertical(|ui| {
                let (rect, _) = ui.allocate_exact_size(BAR, Sense::hover());
                let painter = ui.painter();
                let mut full = rect;
                full.min.y = rect.max.y - rect.height() * fill;
                painter.rect_filled(full, CornerRadius::same(2), ACCENT_PIANO);
                painter.rect_stroke(
                    rect,
                    CornerRadius::same(2),
                    Stroke::new(1.0_f32, TEXT_MUTED),
                    egui::StrokeKind::Inside,
                );
                ui.label(egui::RichText::new(name).size(9.0).color(TEXT_MUTED));
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bars_follow_the_pedal_positions() {
        assert_eq!(fills(None), [0.0; 3]);
        let t = Telemetry {
            pedals: [255, 0, 128],
            ..Telemetry::default()
        };
        let [left, middle, right] = fills(Some(&t));
        assert_eq!((left, middle), (1.0, 0.0));
        assert!((right - 0.5).abs() < 0.01);
    }

    #[test]
    fn it_draws_without_a_running_engine() {
        let ctx = egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| show(ui, None));
        });
    }
}

//! EXTERN of the focused Synth layer (manual p.46-47, Shift+Mode on the panel) and its dials
//! CC VAL 1, CC VAL 2 and PROGRAM, shown while the layer is an Extern layer.

use crate::audio::{AudioCommand, AudioHandle, SynthEdit};
use crate::modern_ui::state::ModernUiState;
use crate::modern_ui::theme::{ACCENT_SYNTH, TEXT_MUTED};
use crate::modern_ui::widgets::chip_button;
use crate::panel::Stage4PanelState;
use egui::Ui;

/// Dial captions, in the order of `SynthLayerUi::extern_vals`.
const DIALS: [&str; 3] = ["CC VAL 1", "CC VAL 2", "PROGRAM"];

/// The edit a turn of dial `index` of Synth layer `layer` sends.
fn dial_edit(layer: u8, index: usize, value: u8) -> SynthEdit {
    match index {
        0 | 1 => SynthEdit::ExternCc {
            layer,
            slot: index as u8,
            value,
        },
        _ => SynthEdit::ExternProgram {
            layer,
            program: value,
        },
    }
}

pub(super) fn show(
    ui: &mut Ui,
    state: &mut Stage4PanelState,
    modern: &mut ModernUiState,
    audio: &AudioHandle,
    sf: usize,
) {
    let layer = &mut state.synth_ui.layers[sf];
    ui.horizontal(|ui| {
        if chip_button(ui, "Extern", layer.extern_on, ACCENT_SYNTH)
            .on_hover_text("EXTERN: this layer sends MIDI and makes no sound")
            .clicked()
        {
            layer.extern_on = !layer.extern_on;
            audio.send_command(AudioCommand::Synth(SynthEdit::Extern {
                layer: sf as u8,
                on: layer.extern_on,
            }));
            modern.dirty = true;
        }
        if !layer.extern_on {
            return;
        }
        for (index, caption) in DIALS.iter().enumerate() {
            ui.label(egui::RichText::new(*caption).size(9.0).color(TEXT_MUTED));
            let dial = egui::DragValue::new(&mut layer.extern_vals[index]).range(0..=127);
            if ui.add(dial).changed() {
                let edit = dial_edit(sf as u8, index, layer.extern_vals[index]);
                audio.send_command(AudioCommand::Synth(edit));
                modern.dirty = true;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_dials_send_their_own_edits() {
        assert!(matches!(
            dial_edit(1, 1, 9),
            SynthEdit::ExternCc {
                layer: 1,
                slot: 1,
                value: 9
            }
        ));
        assert!(matches!(
            dial_edit(2, 2, 5),
            SynthEdit::ExternProgram {
                layer: 2,
                program: 5
            }
        ));
    }

    fn texts(state: &mut Stage4PanelState) -> Vec<String> {
        let ctx = egui::Context::default();
        let (audio, _rx) = AudioHandle::new();
        let mut modern = ModernUiState::new(true);
        let out = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| show(ui, state, &mut modern, &audio, 1));
        });
        out.shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_dials_show_only_for_an_extern_layer() {
        let mut state = Stage4PanelState::default();
        assert!(!texts(&mut state).iter().any(|t| t == "PROGRAM"));
        state.synth_ui.layers[1].extern_on = true;
        let shown = texts(&mut state);
        assert!(
            DIALS.iter().all(|d| shown.iter().any(|t| t == d)),
            "{shown:?}"
        );
    }
}

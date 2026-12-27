//! Layer SOLO of the Program area (manual p.15 and p.42): the SOLO chip of the ribbon monitors the
//! layer whose button was pressed last. SOLO again or Escape leaves; a loaded program ends it.
//!
//! Standalone app only: the plugin's engine has no host parameter for a monitor state. The
//! section `S` chips are a different function (they switch the other sections off).

use crate::audio::{AudioCommand, AudioHandle, ProgramEdit};
use crate::modern_ui::theme::ACCENT_WARN;
use crate::modern_ui::widgets::chip_button;
use crate::modern_ui::zones::{LayerKb, Section};
use crate::modern_ui::ModernUiState;
use crate::panel::Stage4PanelState;
use nord_core::morph::LayerId;

/// The layer SOLO monitors: the focused layer of the section whose layer button was pressed
/// last. Before any press it is the first section whose focused layer is on, else Organ.
fn target(kb: &LayerKb, state: &Stage4PanelState) -> LayerId {
    let on = [
        state.organ_a_active,
        state.organ_b_active,
        state.piano_a_active,
        state.piano_b_active,
        state.synth_a_active,
        state.synth_b_active,
        state.synth_c_active,
    ];
    let slot = |s: Section| s.first_layer() + kb.focus(s);
    let section = kb.last_section().unwrap_or_else(|| {
        [Section::Organ, Section::Piano, Section::Synth]
            .into_iter()
            .find(|&s| on[slot(s)])
            .unwrap_or(Section::Organ)
    });
    LayerId::ALL[slot(section)]
}

fn name(layer: LayerId) -> &'static str {
    match layer {
        LayerId::OrganA => "ORG A",
        LayerId::OrganB => "ORG B",
        LayerId::PianoA => "PNO A",
        LayerId::PianoB => "PNO B",
        LayerId::SynthA => "SYN A",
        LayerId::SynthB => "SYN B",
        LayerId::SynthC => "SYN C",
    }
}

/// Escape leaves SOLO (the manual's EXIT) when no overlay is open; with one open it only closes
/// that. Runs before [`super::shortcuts::handle`], which closes the overlays.
pub(super) fn escape(ctx: &egui::Context, state: &mut Stage4PanelState, modern: &ModernUiState) {
    let overlay = modern.browser_open
        || modern.save_modal_open
        || modern.settings_open
        || modern.setup_wizard_open;
    if !overlay && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        state.program_ui.layer_solo = false;
    }
}

/// The SOLO chip, and the engine command when the monitored layer changed.
pub(super) fn chip(
    ui: &mut egui::Ui,
    state: &mut Stage4PanelState,
    modern: &ModernUiState,
    audio: &AudioHandle,
) {
    if !modern.app_shortcuts {
        return;
    }
    let layer = target(&modern.kb, state);
    let label = if state.program_ui.layer_solo {
        format!("SOLO {}", name(layer))
    } else {
        "SOLO".to_string()
    };
    if chip_button(ui, &label, state.program_ui.layer_solo, ACCENT_WARN)
        .on_hover_text("Hear only the layer whose button was pressed last (SOLO or Esc leaves)")
        .clicked()
    {
        state.program_ui.layer_solo = !state.program_ui.layer_solo;
    }
    let want = state.program_ui.layer_solo.then_some(layer);
    // A full command queue: try again on the next frame.
    if want != state.program_ui.layer_solo_sent
        && audio.send_command(AudioCommand::Program(ProgramEdit::LayerMonitor(want)))
    {
        state.program_ui.layer_solo_sent = want;
    }
}

#[cfg(test)]
mod tests;

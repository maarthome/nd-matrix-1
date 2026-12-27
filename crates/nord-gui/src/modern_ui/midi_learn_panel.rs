//! The MIDI learn list in Settings > MIDI (standalone): one row per bindable control with Learn,
//! range, invert, channel and Clear. Spec: `midi-and-control.md` section 6.2.

use crate::midi_learn::{targets::TARGETS, LearnHub};
use crate::modern_ui::theme;
use nord_core::midi_learn::{Binding, Source};

/// One user action of a row.
#[derive(Debug, Clone, PartialEq)]
enum Action {
    Learn(&'static str),
    Cancel,
    /// The edited binding replaces the one of its control.
    Set(Binding),
    Clear(&'static str),
    ClearAll,
}

fn act(hub: &LearnHub, action: Action) {
    match action {
        Action::Learn(id) => {
            hub.learn(id);
        }
        Action::Cancel => hub.cancel(),
        // Replacing an existing binding cannot find the map full.
        Action::Set(binding) => hub.edit(|map| {
            let _ = map.bind(binding);
        }),
        Action::Clear(id) => hub.edit(|map| {
            map.unbind(id);
        }),
        Action::ClearAll => {
            hub.cancel();
            hub.edit(|map| map.clear());
        }
    }
}

fn channel_of(source: Source) -> Option<u8> {
    match source {
        Source::Cc { channel, .. }
        | Source::PitchBend { channel }
        | Source::Aftertouch { channel }
        | Source::ProgramChange { channel, .. } => channel,
    }
}

fn with_channel(mut source: Source, new: Option<u8>) -> Source {
    match &mut source {
        Source::Cc { channel, .. }
        | Source::PitchBend { channel }
        | Source::Aftertouch { channel }
        | Source::ProgramChange { channel, .. } => *channel = new,
    }
    source
}

/// What the controller sends, as a user reads it (channels and programs from 1 as on the panel).
fn describe(source: Source) -> String {
    let what = match source {
        Source::Cc { controller, .. } => format!("CC {controller}"),
        Source::PitchBend { .. } => "Pitch bend".to_string(),
        Source::Aftertouch { .. } => "Aftertouch".to_string(),
        Source::ProgramChange { program, .. } => format!("Program {}", u16::from(program) + 1),
    };
    match channel_of(source) {
        Some(c) => format!("{what}, ch {}", c + 1),
        None => format!("{what}, any ch"),
    }
}

/// Range, invert and channel of one binding; `Some` when the user changed something.
fn edit_row(ui: &mut egui::Ui, mut binding: Binding) -> Option<Binding> {
    let mut changed = false;
    for (label, end) in [("Min", &mut binding.min), ("Max", &mut binding.max)] {
        let mut percent = *end * 100.0;
        ui.label(egui::RichText::new(label).size(10.0));
        let drag = egui::DragValue::new(&mut percent)
            .range(0.0..=100.0)
            .suffix("%")
            .max_decimals(0);
        if ui.add(drag).changed() {
            *end = percent / 100.0;
            changed = true;
        }
    }
    changed |= ui.checkbox(&mut binding.invert, "Invert").changed();
    let learned = channel_of(binding.source);
    let mut any = learned.is_none();
    if ui.checkbox(&mut any, "Any channel").changed() {
        // Turning it off again falls back to channel 1; Learn picks up the real one.
        binding.source = with_channel(binding.source, (!any).then_some(0));
        changed = true;
    }
    changed.then_some(binding)
}

/// Draws the list and applies what the user did.
pub fn show(ui: &mut egui::Ui, hub: &LearnHub) {
    let map = hub.map();
    let learning = hub.learning();
    let mut actions = Vec::new();
    ui.spacing_mut().item_spacing.x = 8.0;
    ui.label(
        egui::RichText::new("Press Learn, then move a knob, fader, stick or button.")
            .size(11.0)
            .color(theme::text_secondary()),
    );
    for target in TARGETS {
        let binding = map.get(target.id);
        ui.horizontal_wrapped(|ui| {
            ui.add_sized(
                [100.0, 18.0],
                egui::Label::new(egui::RichText::new(target.name).size(11.0)),
            );
            if learning == Some(target.id) {
                if ui.button("Cancel").clicked() {
                    actions.push(Action::Cancel);
                }
                ui.label("Move a control...");
            } else if ui.button("Learn").clicked() {
                actions.push(Action::Learn(target.id));
            }
            if let Some(binding) = binding {
                ui.label(egui::RichText::new(describe(binding.source)).strong());
                if let Some(edited) = edit_row(ui, binding.clone()) {
                    actions.push(Action::Set(edited));
                }
                if ui.button("Clear").clicked() {
                    actions.push(Action::Clear(target.id));
                }
            }
        });
    }
    if !map.bindings().is_empty() && ui.button("Clear all").clicked() {
        actions.push(Action::ClearAll);
    }
    for action in actions {
        act(hub, action);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CC: Source = Source::Cc {
        channel: Some(0),
        controller: 74,
    };

    #[test]
    fn sources_read_with_one_based_numbers() {
        assert_eq!(describe(CC), "CC 74, ch 1");
        assert_eq!(describe(with_channel(CC, None)), "CC 74, any ch");
        let program = Source::ProgramChange {
            channel: Some(15),
            program: 127,
        };
        assert_eq!(describe(program), "Program 128, ch 16");
    }

    #[test]
    fn actions_edit_and_clear_the_bindings() {
        let hub = LearnHub::default();
        act(&hub, Action::Learn("master_level"));
        assert_eq!(hub.learning(), Some("master_level"));
        act(&hub, Action::Cancel);
        assert_eq!(hub.learning(), None);

        let mut binding = Binding::new(CC, "master_level");
        binding.invert = true;
        act(&hub, Action::Set(binding.clone()));
        act(&hub, Action::Set(Binding::new(CC, "rotary_drive")));
        assert_eq!(hub.map().get("master_level"), Some(&binding));
        act(&hub, Action::Clear("master_level"));
        assert_eq!(hub.map().bindings().len(), 1);
        act(&hub, Action::Learn("master_level"));
        act(&hub, Action::ClearAll);
        assert!(hub.map().bindings().is_empty());
        assert_eq!(hub.learning(), None);
    }

    #[test]
    fn the_list_draws_bound_unbound_and_learning_rows() {
        let hub = LearnHub::default();
        act(&hub, Action::Set(Binding::new(CC, "master_level")));
        act(&hub, Action::Learn("organ_a_level"));
        let ctx = egui::Context::default();
        let out = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| show(ui, &hub));
        });
        let text = format!("{:?}", out.shapes);
        for wanted in ["CC 74, ch 1", "Move a control...", "Rotary speed"] {
            assert!(text.contains(wanted), "{wanted}");
        }
    }

    #[test]
    fn closing_settings_cancels_a_waiting_learn() {
        use crate::modern_ui::{render_modern_ui, ModernUiState};
        let (audio, _rx) = crate::audio::AudioHandle::new();
        audio.midi_learn().learn("master_level");
        let mut state = crate::panel::Stage4PanelState::default();
        let mut modern = ModernUiState::new(true);
        let mut library = crate::library::BackupLibraryState::new();
        let mut os_update = crate::os_update_panel::OsUpdatePanel::with_args(None, None, &[]);
        for (open, waiting) in [(true, Some("master_level")), (false, None)] {
            modern.settings_open = open;
            let ctx = egui::Context::default();
            let _ = ctx.run(Default::default(), |ctx| {
                render_modern_ui(
                    ctx,
                    &mut state,
                    &mut modern,
                    &audio,
                    &mut library,
                    &mut os_update,
                );
            });
            assert_eq!(audio.midi_learn().learning(), waiting);
        }
    }
}

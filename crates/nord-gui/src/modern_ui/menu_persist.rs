//! Settings menu values and the MIDI input choice across restarts of the standalone app.
//!
//! The hardware keeps its menu settings through a power cycle (manual p.57-64). The plugin does
//! not use this: its settings are host parameters saved with the project.

use crate::audio::midi_ports::MidiChoice;
use crate::audio::{AudioCommand, AudioHandle, ProgramEdit, SettingsEdit};
use crate::panel::ui_state::MenuUi;
use nord_panel::menus::{all_items, find_item, ItemKind, MenuItem, Value};
use nord_panel::Binding;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A menu value as `modern_ui.json` stores it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum StoredValue {
    Bool(bool),
    Index(usize),
    Int(i32),
    Float(f32),
}

/// A MIDI input choice other than "first port found".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum StoredMidiInput {
    Off,
    Port(String),
}

pub fn stored_midi(choice: &MidiChoice) -> Option<StoredMidiInput> {
    match choice {
        MidiChoice::First => None,
        MidiChoice::Off => Some(StoredMidiInput::Off),
        MidiChoice::Port(n) => Some(StoredMidiInput::Port(n.clone())),
    }
}

pub fn midi_choice(stored: &StoredMidiInput) -> MidiChoice {
    match stored {
        StoredMidiInput::Off => MidiChoice::Off,
        StoredMidiInput::Port(n) => MidiChoice::Port(n.clone()),
    }
}

/// The items of `menu` that differ from their default.
pub fn menu_snapshot(menu: &MenuUi) -> BTreeMap<String, StoredValue> {
    all_items()
        .into_iter()
        .filter_map(|(_, item)| {
            let v = menu.value(&item);
            let stored = match v {
                _ if v == item.default => return None,
                Value::Bool(b) => StoredValue::Bool(b),
                Value::Index(i) => StoredValue::Index(i),
                Value::Int(i) => StoredValue::Int(i),
                Value::Float(f) => StoredValue::Float(f),
                Value::None => return None,
            };
            Some((item.id.to_string(), stored))
        })
        .collect()
}

/// `stored` as a value `item` accepts: the kind must match, numbers are clamped to the range.
fn accept(item: &MenuItem, stored: StoredValue) -> Option<Value> {
    match (item.kind, stored) {
        (ItemKind::Toggle, StoredValue::Bool(b)) => Some(Value::Bool(b)),
        (ItemKind::Enum(c), StoredValue::Index(i)) if i < c.len() => Some(Value::Index(i)),
        (ItemKind::Int { min, max, .. }, StoredValue::Int(i)) => {
            Some(Value::Int(i.clamp(min, max)))
        }
        (ItemKind::Float { min, max, .. }, StoredValue::Float(f)) if f.is_finite() => {
            Some(Value::Float(f.clamp(min, max)))
        }
        _ => None,
    }
}

/// Puts the saved values into `menu` and sends the engine-bound ones. Unknown ids and values of
/// the wrong kind are dropped.
pub fn restore_menu(
    stored: &BTreeMap<String, StoredValue>,
    menu: &mut MenuUi,
    audio: &AudioHandle,
) {
    for (id, value) in stored {
        let Some(item) = find_item(id) else { continue };
        let Some(value) = accept(&item, *value) else {
            continue;
        };
        menu.set(item.id, value);
        if matches!(item.binding, Binding::Bound(_)) {
            audio.send_command(AudioCommand::Program(ProgramEdit::Settings(SettingsEdit {
                id: item.id,
                value,
            })));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modern_ui::persist::{load_from, snapshot};
    use crate::modern_ui::shared_prefs::save_app_prefs;
    use crate::modern_ui::ModernUiState;

    #[test]
    fn menu_values_and_midi_input_survive_a_restart() {
        let mut menu = MenuUi::default();
        menu.set("system.2.transpose", Value::Int(4));
        menu.set_memory_protect(false);

        let modern = ModernUiState::new(true);
        let mut prefs = snapshot(&modern, None);
        prefs.menu = menu_snapshot(&menu);
        prefs.midi_input = stored_midi(&MidiChoice::Port("Keys B".into()));
        let path = std::env::temp_dir()
            .join(format!("ndm1-menu-persist-{}", std::process::id()))
            .join("modern_ui.json");
        // A second run overwrites an older file, as the app does on exit.
        save_app_prefs(&path, &snapshot(&modern, None), snapshot(&modern, None)).unwrap();
        save_app_prefs(&path, &snapshot(&modern, None), prefs).unwrap();

        let loaded = load_from(&path).unwrap();
        let mut restored = MenuUi::default();
        let (audio, rx) = AudioHandle::new();
        restore_menu(&loaded.menu, &mut restored, &audio);
        let transpose = find_item("system.2.transpose").unwrap();
        assert_eq!(restored.value(&transpose), Value::Int(4));
        assert!(!restored.memory_protect());
        assert!(rx.try_iter().any(|c| matches!(
            c,
            AudioCommand::Program(ProgramEdit::Settings(SettingsEdit {
                id: "system.2.transpose",
                value: Value::Int(4),
            }))
        )));
        assert_eq!(
            loaded.midi_input.as_ref().map(midi_choice),
            Some(MidiChoice::Port("Keys B".into()))
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn bad_saved_values_are_dropped_or_clamped() {
        let stored = BTreeMap::from([
            ("system.2.transpose".to_string(), StoredValue::Int(99)),
            ("system.3.fine_tune".to_string(), StoredValue::Bool(true)),
            ("no.such.item".to_string(), StoredValue::Int(1)),
        ]);
        let mut menu = MenuUi::default();
        let (audio, rx) = AudioHandle::new();
        restore_menu(&stored, &mut menu, &audio);
        let transpose = find_item("system.2.transpose").unwrap();
        assert_eq!(menu.value(&transpose), Value::Int(6));
        assert_eq!(rx.try_iter().count(), 1);
    }
}

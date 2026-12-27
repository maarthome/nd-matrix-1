use super::*;
use crate::audio::AudioCommand;

struct App {
    ctx: egui::Context,
    state: Stage4PanelState,
    modern: ModernUiState,
    audio: AudioHandle,
    rx: crossbeam_channel::Receiver<AudioCommand>,
    chip: egui::Pos2,
}

impl App {
    fn new(standalone: bool) -> Self {
        let (audio, rx) = AudioHandle::new();
        let mut modern = ModernUiState::new(true);
        modern.app_shortcuts = standalone;
        let mut app = Self {
            ctx: egui::Context::default(),
            state: Stage4PanelState::default(),
            modern,
            audio,
            rx,
            chip: egui::Pos2::ZERO,
        };
        app.frame(Vec::new());
        app
    }

    /// One frame; returns the monitor commands it sent.
    fn frame(&mut self, events: Vec<egui::Event>) -> Vec<Option<LayerId>> {
        let input = egui::RawInput {
            events,
            ..Default::default()
        };
        let _ = self.ctx.run(input, |ctx| {
            escape(ctx, &mut self.state, &self.modern);
            egui::CentralPanel::default().show(ctx, |ui| {
                self.chip = ui.cursor().min + egui::vec2(8.0, 8.0);
                chip(ui, &mut self.state, &self.modern, &self.audio);
            });
        });
        self.rx
            .try_iter()
            .filter_map(|c| match c {
                AudioCommand::Program(ProgramEdit::LayerMonitor(layer)) => Some(layer),
                _ => None,
            })
            .collect()
    }

    fn click(&mut self) -> Vec<Option<LayerId>> {
        let pos = self.chip;
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        self.frame(vec![
            egui::Event::PointerMoved(pos),
            button(true),
            button(false),
        ])
    }

    fn escape(&mut self) -> Vec<Option<LayerId>> {
        self.frame(vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }])
    }
}

#[test]
fn solo_follows_the_last_pressed_layer_and_a_second_press_leaves() {
    let mut app = App::new(true);
    app.modern.kb.select_layer(Section::Piano, 1);
    assert_eq!(app.click(), [Some(LayerId::PianoB)]);
    app.modern.kb.select_layer(Section::Synth, 2);
    assert_eq!(app.frame(Vec::new()), [Some(LayerId::SynthC)]);
    assert_eq!(app.frame(Vec::new()), [], "sent once");
    assert_eq!(app.click(), [None]);
}

#[test]
fn escape_leaves_solo_after_the_overlays() {
    let mut app = App::new(true);
    app.click();
    app.modern.browser_open = true;
    assert_eq!(app.escape(), [], "Escape belongs to the open overlay");
    app.modern.browser_open = false;
    assert_eq!(app.escape(), [None]);
    assert!(!app.state.program_ui.layer_solo);
}

#[test]
fn a_loaded_program_ends_solo() {
    let mut app = App::new(true);
    app.click();
    app.state
        .apply_program(&nord_core::cbin::ProgramDecoded::default());
    assert_eq!(app.frame(Vec::new()), [None]);
}

#[test]
fn before_any_press_solo_takes_the_first_section_that_is_on() {
    let kb = LayerKb::default();
    let state = Stage4PanelState {
        organ_a_active: false,
        piano_a_active: true,
        ..Default::default()
    };
    assert_eq!(target(&kb, &state), LayerId::PianoA);
}

#[test]
fn the_plugin_editor_has_no_solo_chip() {
    let mut app = App::new(false);
    assert_eq!(app.click(), []);
    assert!(!app.state.program_ui.layer_solo);
}

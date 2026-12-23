//! Run options are not program state: Undo, Redo, recall and paste put stored layers back, and
//! those take over the options the engine has now, not the ones they were captured with.

use super::tests_layer_init_keeps::{assert_same, option_sets, set_all};
use super::*;
use crate::render_opts::FirmwareOptions;

/// The options are set between `store` and `restore`, the order in which a stored layer is stale.
struct Path {
    name: &'static str,
    store: fn(&mut Stage4Engine),
    restore: fn(&mut Stage4Engine),
}

fn paste_and_swap_layers(e: &mut Stage4Engine) {
    for (from, to) in [
        (LayerId::OrganA, LayerId::OrganB),
        (LayerId::PianoA, LayerId::PianoB),
        (LayerId::SynthA, LayerId::SynthB),
    ] {
        e.copy_layer(from);
        e.paste_layer(to).unwrap();
        e.swap_layers(from, to).unwrap();
    }
}

fn swap_in_a_stored_state(e: &mut Stage4Engine) {
    // parked in the clipboard between store and restore
    let Some(clipboard::Clip::Program(mut state)) = e.clipboard.take() else {
        panic!("a stored program");
    };
    e.swap_state(&mut state, StateMask::ALL);
}

const PATHS: &[Path] = &[
    Path {
        name: "recall",
        store: |e| e.copy_program(),
        restore: |e| {
            let Some(clipboard::Clip::Program(state)) = e.clipboard.take() else {
                panic!("a stored program");
            };
            e.apply_state(state);
        },
    },
    Path {
        name: "swap_state (standalone Undo, paste, recall)",
        store: |e| e.copy_program(),
        restore: swap_in_a_stored_state,
    },
    Path {
        name: "undo",
        store: |e| e.begin_undoable(UndoOp::ProgramChange),
        restore: |e| assert!(e.undo().is_some()),
    },
    Path {
        name: "redo",
        store: |e| {
            e.begin_undoable(UndoOp::ProgramChange);
            e.undo();
        },
        restore: |e| assert!(e.redo().is_some()),
    },
    Path {
        name: "undo of Layer Init",
        store: |e| e.layer_init(LayerInitTarget::All),
        restore: |e| assert!(e.undo().is_some()),
    },
    Path {
        name: "program paste",
        store: |e| e.copy_program(),
        restore: |e| e.paste_program().unwrap(),
    },
    Path {
        name: "layer paste and swap",
        store: |_| {},
        restore: paste_and_swap_layers,
    },
];

fn check(path: &Path, name: &str, options: &FirmwareOptions) {
    // the reference had the options before anything was stored
    let mut reference = Box::new(Stage4Engine::new(48_000.0));
    set_all(&mut reference, options);
    (path.store)(&mut reference);
    (path.restore)(&mut reference);
    let mut e = Box::new(Stage4Engine::new(48_000.0));
    (path.store)(&mut e);
    set_all(&mut e, options);
    (path.restore)(&mut e);
    let at = |layer: &str| format!("{}, {name}: {layer}", path.name);
    assert_same(&at("Synth A"), &e.synth_a, &reference.synth_a);
    assert_same(&at("Synth B"), &e.synth_b, &reference.synth_b);
    assert_same(&at("Synth C"), &e.synth_c, &reference.synth_c);
    assert_same(&at("Piano A"), &e.piano_a, &reference.piano_a);
    assert_same(&at("Piano B"), &e.piano_b, &reference.piano_b);
    assert_same(&at("Organ A"), &e.organ_a, &reference.organ_a);
    assert_same(&at("Organ B"), &e.organ_b, &reference.organ_b);
}

#[test]
fn stored_layers_take_over_the_current_run_options() {
    for path in PATHS {
        for (name, options) in option_sets() {
            check(path, name, &options);
        }
    }
}

/// A new `FirmwareOptions` field fails here until an option set of these tests (and of the Layer
/// Init test) turns it away from its default, so a layer switch cannot go unchecked.
#[test]
fn the_option_sets_change_every_field() {
    // top-level `name: value` blocks of the pretty dump
    let fields = |o: &FirmwareOptions| -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for line in format!("{o:#?}").lines().skip(1) {
            if line.starts_with("    ") && !line.starts_with("     ") && line.contains(':') {
                out.push(line.to_string());
            } else if let Some(last) = out.last_mut() {
                last.push_str(line);
            }
        }
        out
    };
    let default = fields(&FirmwareOptions::default());
    let sets: Vec<_> = option_sets().iter().map(|(_, o)| fields(o)).collect();
    let unchanged: Vec<&str> = default
        .iter()
        .enumerate()
        .filter(|(i, field)| sets.iter().all(|s| s[*i] == **field))
        .map(|(_, field)| field.trim())
        .collect();
    assert!(unchanged.is_empty(), "never turned on: {unchanged:#?}");
}

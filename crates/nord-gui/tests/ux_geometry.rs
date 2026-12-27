//! Geometry of the Modern UI, read from AccessKit and the painted shapes at several window sizes:
//! no control covers another, rows and columns line up, heights are consistent, text stays inside
//! its clip rectangle, small hit targets are listed, and the control rectangles match a snapshot.
//!
//! Linux only, like `ux_walkthrough.rs` (egui_kittest is a Linux dev dependency).
#![cfg(target_os = "linux")]

use egui::accesskit::Role;
use egui::{Rect, Shape, Vec2};
use egui_kittest::{kittest::Queryable, Harness};
use nord_gui::audio::AudioHandle;
use nord_gui::library::BackupLibraryState;
use nord_gui::modern_ui::state::{LayoutMode, SectionTab, SynthSubTab};
use nord_gui::modern_ui::{render_modern_ui, ModernUiState};
use nord_gui::os_update_panel::OsUpdatePanel;
use nord_gui::panel::Stage4PanelState;
use std::fmt::Write;

/// Window widths checked; the height is tall enough that no bay is scrolled under the footer.
const WIDTHS: [f32; 4] = [1280.0, 1512.0, 1728.0, 1920.0];
const TALL: f32 = 1600.0;
/// WCAG 2.2 success criterion 2.5.8, in points.
const MIN_TARGET: f32 = 24.0;
/// How far two centre lines or edges of one row may differ.
const TOLERANCE: f32 = 0.5;

#[derive(Debug, Clone)]
struct Control {
    label: String,
    rect: Rect,
}

struct Screen {
    controls: Vec<Control>,
    /// Every painted text with its clip rectangle.
    texts: Vec<(String, Rect, Rect)>,
    /// Section cards: painted rectangles with the card corner radius.
    cards: Vec<Rect>,
    width: f32,
}

fn flatten<'a>(shape: &'a Shape, out: &mut Vec<&'a Shape>) {
    match shape {
        Shape::Vec(v) => v.iter().for_each(|s| flatten(s, out)),
        s => out.push(s),
    }
}

fn screen(width: f32, set: impl Fn(&mut ModernUiState)) -> Screen {
    let (audio, _rx) = AudioHandle::new();
    let mut modern = ModernUiState::new(true);
    modern.setup_wizard_open = false;
    set(&mut modern);
    let mut state = Stage4PanelState::default();
    let mut library = BackupLibraryState::new();
    let mut os = OsUpdatePanel::with_args(None, None, &[]);
    let mut h = Harness::builder()
        .with_size(Vec2::new(width, TALL))
        .build(move |ctx| {
            render_modern_ui(ctx, &mut state, &mut modern, &audio, &mut library, &mut os);
        });
    h.run_steps(4);
    let controls = h
        .node()
        .query_all(egui_kittest::kittest::By::new().predicate(|_| true))
        .filter(|n| {
            matches!(
                n.role(),
                Role::Button | Role::ComboBox | Role::Slider | Role::SpinButton
            )
        })
        .filter_map(|n| {
            let r = n.raw_bounds()?;
            Some(Control {
                label: n.label().unwrap_or_default(),
                rect: Rect::from_min_max(
                    egui::pos2(r.x0 as f32, r.y0 as f32),
                    egui::pos2(r.x1 as f32, r.y1 as f32),
                ),
            })
        })
        .collect();
    let mut texts = Vec::new();
    let mut cards = Vec::new();
    for clipped in &h.output().shapes {
        let mut flat = Vec::new();
        flatten(&clipped.shape, &mut flat);
        for s in flat {
            match s {
                Shape::Text(t) => texts.push((
                    t.galley.text().to_owned(),
                    t.galley.rect.translate(t.pos.to_vec2()),
                    clipped.clip_rect,
                )),
                Shape::Rect(r) if r.corner_radius.nw == 9 && r.rect.width() > 300.0 => {
                    cards.push(r.rect)
                }
                _ => {}
            }
        }
    }
    Screen {
        controls,
        texts,
        cards,
        width,
    }
}

impl Screen {
    fn all(&self, label: &str) -> Vec<Rect> {
        self.controls
            .iter()
            .filter(|c| c.label == label)
            .map(|c| c.rect)
            .collect()
    }

    fn one(&self, label: &str) -> Rect {
        *self
            .all(label)
            .first()
            .unwrap_or_else(|| panic!("no control {label:?} at {}", self.width))
    }

    fn text(&self, text: &str) -> Rect {
        self.texts
            .iter()
            .find(|t| t.0 == text)
            .unwrap_or_else(|| panic!("no text {text:?} at {}", self.width))
            .1
    }

    /// The named controls share one centre line and, when `height` is given, that height.
    fn row(&self, labels: &[&str], height: Option<f32>) {
        let first = self.one(labels[0]);
        for label in labels {
            let r = self.one(label);
            assert!(
                (r.center().y - first.center().y).abs() <= TOLERANCE,
                "{} wide: {label} centre {} and {} centre {}",
                self.width,
                r.center().y,
                labels[0],
                first.center().y
            );
            if let Some(h) = height {
                assert!(
                    (r.height() - h).abs() <= TOLERANCE,
                    "{} wide: {label} is {} high, not {h}",
                    self.width,
                    r.height()
                );
            }
        }
    }
}

/// The screens the generic checks run on.
fn screens() -> Vec<(&'static str, Screen)> {
    let mut all = Vec::new();
    for width in WIDTHS {
        all.push(("auto", screen(width, |_| {})));
    }
    all.push((
        "tabs synth env",
        screen(1280.0, |m| {
            m.layout = LayoutMode::Compact;
            m.active_section_tab = SectionTab::Synth;
            m.synth_sub_tab = SynthSubTab::EnvLfo;
        }),
    ));
    all.push((
        "tabs synth arp",
        screen(1280.0, |m| {
            m.layout = LayoutMode::Compact;
            m.active_section_tab = SectionTab::Synth;
            m.synth_sub_tab = SynthSubTab::ArpGate;
        }),
    ));
    all.push(("inline", screen(2400.0, |m| m.layout = LayoutMode::Inline)));
    all
}

#[test]
fn no_control_covers_another_or_leaves_the_window() {
    for (name, s) in screens() {
        for (i, a) in s.controls.iter().enumerate() {
            assert!(
                a.rect.left() >= -TOLERANCE && a.rect.right() <= s.width + TOLERANCE,
                "{name} {}: {a:?} leaves the window",
                s.width
            );
            for b in &s.controls[i + 1..] {
                let both = a.rect.intersect(b.rect);
                assert!(
                    both.width() <= TOLERANCE || both.height() <= TOLERANCE,
                    "{name} {}: {a:?} covers {b:?}",
                    s.width
                );
            }
        }
    }
}

#[test]
fn no_text_is_cut_by_its_container() {
    for (name, s) in screens() {
        for (text, rect, clip) in &s.texts {
            assert!(
                rect.left() >= clip.left() - TOLERANCE && rect.right() <= clip.right() + TOLERANCE,
                "{name} {}: {text:?} {rect:?} cut by {clip:?}",
                s.width
            );
        }
    }
}

#[test]
fn the_bars_and_headers_share_one_centre_line_and_height() {
    for width in WIDTHS {
        let s = screen(width, |_| {});
        let top = [
            "Previous", "Favorite", "Next", "+ New", "Save", "Undo", "Setup", "Theme", "Settings",
            "!",
        ];
        s.row(&top, Some(24.0));
        s.row(
            &["Previous", "TAP", "PED", "Auto", "Tabs", "A-", "A+", "Knob"],
            None,
        );
        let ribbon = [
            "Mod Wheel",
            "Aftertouch",
            "Ctrl Pedal",
            "CLEAR",
            "I",
            "II",
            "C4",
        ];
        s.row(&ribbon, None);
        for caption in ["MORPH", "SCENE", "SPLIT", "TRANSP"] {
            let y = s.text(caption).center().y;
            let pill = s.one("CLEAR").center().y;
            assert!(
                (y - pill).abs() <= 1.0,
                "{width}: {caption} {y}, CLEAR {pill}"
            );
        }
        s.row(&["B3 Classic", "Init", "S", "FX"], Some(22.0));
    }
}

#[test]
fn organ_captions_and_chips_form_columns() {
    for width in WIDTHS {
        let s = screen(width, |_| {});
        let column = s.one("B3").left();
        for first in ["Slow", "A", "On"] {
            // `A` is also the layer letter: take the chip in the caption's row.
            let x = s
                .all(first)
                .iter()
                .map(|r| r.left())
                .find(|x| (x - column).abs() <= TOLERANCE);
            assert!(x.is_some(), "{width}: {first} does not start at {column}");
        }
        for (caption, chip) in [
            ("MODEL", "B3"),
            ("ROTARY", "Slow"),
            ("VIB/CHOR", "V1"),
            ("PERCUSSION", "On"),
        ] {
            let (text, chip_rect) = (s.text(caption), s.one(chip));
            assert!(
                (text.center().y - chip_rect.center().y).abs() <= 1.0,
                "{width}: {caption} {text:?} off the line of {chip} {chip_rect:?}"
            );
            assert!(text.right() < chip_rect.left(), "{width}: {caption}");
        }
        // The Rotary chips are two lines in the chip column; a third line would push the Synth
        // bay out of the plugin window.
        s.row(&["Slow", "Fast", "Stop Mode"], None);
        s.row(&["Organ", "Mic Wide"], None);
        assert!(
            (s.one("Organ").left() - column).abs() <= TOLERANCE,
            "{width}"
        );
        // Drive sits beside the two rows it belongs to, centred on the pair.
        let (drive, model, rotary) = (s.one("Drive"), s.one("B3"), s.one("Slow"));
        assert!(drive.center().y >= model.top() && drive.center().y <= rotary.bottom());
        assert!(drive.left() > s.one("Pipe 2").right(), "{width}");
    }
}

#[test]
fn effect_knobs_of_one_card_row_line_up() {
    for width in WIDTHS {
        let s = screen(width, |_| {});
        s.row(&["Fdbk", "Mix", "Low", "Mid", "High", "Drv"], Some(24.0));
        s.row(&["Rate", "Amt"], Some(24.0));
    }
}

#[test]
fn bays_of_one_row_end_at_the_same_height() {
    for width in WIDTHS {
        let s = screen(width, |_| {});
        assert_eq!(s.cards.len(), 4, "{width}: {:?}", s.cards);
        for pair in s.cards.chunks(2) {
            assert!(
                (pair[0].top() - pair[1].top()).abs() <= TOLERANCE
                    && (pair[0].bottom() - pair[1].bottom()).abs() <= TOLERANCE,
                "{width}: {pair:?}"
            );
        }
    }
}

fn snapshot_file(name: &str, text: &str) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/snapshots")
        .join(name);
    if std::env::var_os("UPDATE_SNAPSHOTS").is_some() {
        std::fs::write(&path, text).unwrap();
    }
    // Git may check the snapshot out with CRLF line ends.
    let want = std::fs::read_to_string(&path)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert_eq!(want, text, "{name} (UPDATE_SNAPSHOTS=1 to accept)");
}

/// Controls under the WCAG target size, by name. The list only shrinks: a small control that is
/// not on it fails, and so does an entry that is no longer small, so `UPDATE_SNAPSHOTS` does not
/// apply here; edit `tests/snapshots/small_targets.txt` by hand.
#[test]
fn small_hit_targets_are_only_the_listed_ones() {
    let mut small = std::collections::BTreeSet::new();
    for (_, s) in screens() {
        for c in &s.controls {
            if c.rect.width() < MIN_TARGET - TOLERANCE || c.rect.height() < MIN_TARGET - TOLERANCE {
                small.insert(c.label.clone());
            }
        }
    }
    let listed: std::collections::BTreeSet<String> = include_str!("snapshots/small_targets.txt")
        .lines()
        .map(str::to_owned)
        .collect();
    let new: Vec<_> = small.difference(&listed).collect();
    let gone: Vec<_> = listed.difference(&small).collect();
    assert!(
        new.is_empty(),
        "new controls under {MIN_TARGET} pt: {new:?}"
    );
    assert!(
        gone.is_empty(),
        "no longer small, delete from the list: {gone:?}"
    );
}

/// The position of every control of the main screen at 1512 wide, to half a point. A change here
/// is a move on screen: check it is meant, then update.
#[test]
fn control_rectangles_match_the_snapshot() {
    let half = |v: f32| (v * 2.0).round() / 2.0;
    let s = screen(1512.0, |_| {});
    let mut text = String::new();
    for c in &s.controls {
        let r = c.rect;
        let _ = writeln!(
            text,
            "{:?} {},{} {}x{}",
            c.label,
            half(r.left()),
            half(r.top()),
            half(r.width()),
            half(r.height())
        );
    }
    snapshot_file("modern_1512.txt", &text);
}

#[test]
fn the_preset_browser_toolbar_is_one_height() {
    for width in WIDTHS {
        let s = screen(width, |m| m.browser_open = true);
        // `+ New` also names the top bar's button, so take the one on the toolbar's line.
        let line = s.one("Favorites").center().y;
        for label in ["Favorites", "Import", "+ New"] {
            let r = s
                .all(label)
                .into_iter()
                .find(|r| (r.center().y - line).abs() <= TOLERANCE)
                .unwrap_or_else(|| panic!("{width}: {label} is off the toolbar line"));
            assert!(
                (r.height() - 26.0).abs() <= TOLERANCE,
                "{width}: {label} {r:?}"
            );
        }
    }
}

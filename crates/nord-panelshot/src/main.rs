//! Renders the ND Matrix 1 panel headlessly and prints where every control sits.
//!
//! This is the ND Matrix 1 counterpart of the ASR-10's `tools/panelshot`: it drives the same
//! renderer the X11 UI draws (`nord_gui::modern_ui::render_modern_ui`) with no window and no
//! baseview, turns on egui's AccessKit output, and dumps the widget tree as JSON. The MOD GUI
//! generator lays its hot spots out on that geometry, so the hot spots cannot drift away from
//! the panel the way a hand-measured table would.
//!
//!     nord-panelshot [width] [height] > panel.json

use nord_gui::audio::AudioHandle;
use nord_gui::library::BackupLibraryState;
use nord_gui::modern_ui::{apply_modern_visuals, render_modern_ui, ModernUiState};
use nord_gui::os_update_panel::OsUpdatePanel;
use nord_gui::panel::Stage4PanelState;

/// egui settles its layout over the first few frames, so one frame is not enough.
const FRAMES: usize = 6;

fn progress(step: usize, total: usize, what: &str) {
    let width = 28;
    let filled = (width * step) / total.max(1);
    eprint!(
        "\r  [{}{}] {}/{}  {:<34}",
        "#".repeat(filled),
        "-".repeat(width - filled),
        step,
        total,
        what
    );
    if step == total {
        eprintln!();
    }
}

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn main() {
    let mut args = std::env::args().skip(1);
    let w: f32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(1280.0);
    let h: f32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(820.0);

    eprintln!("nord-panelshot: rendering the panel at {w} x {h}, headless");

    eprintln!("  building the panel state the LV2 UI builds");
    let (handle, _edits) = AudioHandle::new();
    let mut panel = Stage4PanelState::default();
    let mut modern = {
        // As in the LV2 UI: never block on the first-run wizard.
        let mut m = ModernUiState::new(true);
        m.setup_wizard_open = false;
        m
    };
    // Defaults on purpose: a geometry dump must not depend on which files this machine has.
    let mut library = BackupLibraryState::default();
    let mut os_update = OsUpdatePanel::new(None, None);

    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    apply_modern_visuals(&ctx);

    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, h));
    let mut update = None;
    for frame in 1..=FRAMES {
        progress(frame, FRAMES, "laying the panel out");
        let input = egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        };
        let out = ctx.run(input, |ctx| {
            library.poll_results(&mut panel, &handle);
            render_modern_ui(ctx, &mut panel, &mut modern, &handle, &mut library, &mut os_update);
        });
        if out.platform_output.accesskit_update.is_some() {
            update = out.platform_output.accesskit_update;
        }
    }

    let Some(update) = update else {
        eprintln!("nord-panelshot: egui reported no AccessKit tree - the feature is off");
        std::process::exit(1);
    };

    eprintln!("  walking {} node(s)", update.nodes.len());

    // Everything AccessKit gave us that has a box on screen.
    let mut items: Vec<Item> = Vec::new();
    for (id, node) in &update.nodes {
        let Some(b) = node.bounds() else { continue };
        items.push(Item {
            id: format!("{id:?}"),
            role: format!("{:?}", node.role()),
            // egui puts a button's text in `label`, but a plain caption's text arrives as
            // `value` instead, so a Label node looks empty if only `label` is read.
            label: node
                .label()
                .filter(|t| !t.is_empty())
                .or_else(|| node.value())
                .unwrap_or_default()
                .to_string(),
            x: b.x0,
            y: b.y0,
            w: b.x1 - b.x0,
            h: b.y1 - b.y0,
        });
    }

    // The captions. A knob's name is the text sitting under it.
    let captions: Vec<Item> = items
        .iter()
        .filter(|i| i.role == "Label" && !i.label.is_empty())
        .cloned()
        .collect();

    // Upstream paints the knobs, drawbars and faders itself, so AccessKit reports them with
    // no name. Pair each one with the nearest caption below it whose centre falls inside the
    // control's own width - that is how the panel reads to the eye, and it needs no edit
    // inside nord-gui. Anything too big or too thin to be a control is left alone.
    let mut named = 0usize;
    let mut guessed = 0usize;
    let mut out: Vec<String> = Vec::with_capacity(items.len());
    for it in &items {
        let (name, how) = if !it.label.is_empty() {
            named += 1;
            (it.label.clone(), "accesskit")
        } else if is_control_shaped(it) {
            match nearest_caption(it, &captions) {
                Some(c) => {
                    guessed += 1;
                    (c, "nearest-caption")
                }
                None => (String::new(), "none"),
            }
        } else {
            (String::new(), "none")
        };
        out.push(format!(
            "    {{ \"id\": \"{}\", \"role\": \"{}\", \"label\": \"{}\", \"name\": \"{}\", \
             \"named_by\": \"{}\", \"x\": {:.2}, \"y\": {:.2}, \"w\": {:.2}, \"h\": {:.2} }}",
            escape(&it.id),
            escape(&it.role),
            escape(&it.label),
            escape(&name),
            how,
            it.x,
            it.y,
            it.w,
            it.h,
        ));
    }

    println!("{{");
    println!("  \"image\": {{ \"w\": {}, \"h\": {} }},", w as i64, h as i64);
    println!("  \"controls\": [");
    println!("{}", out.join(",\n"));
    println!("  ]");
    println!("}}");

    eprintln!(
        "nord-panelshot: {} node(s) with geometry - {} named by AccessKit, \
         {} paired with a caption, {} still unnamed",
        items.len(),
        named,
        guessed,
        items.len() - named - guessed
    );
}

#[derive(Clone)]
struct Item {
    id: String,
    role: String,
    label: String,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

/// A knob, drawbar, fader or lamp is a small box. The panel frame, the keyboard strip and the
/// section separators are not, and pairing them with a caption would only invent nonsense.
fn is_control_shaped(i: &Item) -> bool {
    const MAX: f64 = 140.0;
    const MIN: f64 = 6.0;
    i.w >= MIN && i.h >= MIN && i.w <= MAX && i.h <= MAX
}

/// Captions come in two kinds and egui reports both the same way: a name that never changes
/// ("Detune", "Cutoff") and the control's current reading ("35%", "+0dB", "4Hz"). A hot spot
/// named after a reading would be wrong the moment the knob moves, so readings are refused as
/// names and kept separately. A drawbar's footage ("16'", "5/3'") is a name, not a reading.
fn looks_like_a_reading(t: &str) -> bool {
    if t.ends_with('\'') {
        return false; // a drawbar footage
    }
    let body: &str = t
        .trim_end_matches(|c: char| c.is_ascii_alphabetic() || c == '%' || c == 'k')
        .trim();
    let body = body.trim_start_matches(['+', '-', '\u{00b1}']);
    !body.is_empty()
        && body
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == ',')
}

/// A name is short. The panel also carries sentences of help text, which are captions to
/// AccessKit but never the name of a control.
const MAX_NAME: usize = 24;

/// The caption below `it` whose centre sits within its width, nearest first.
fn nearest_caption(it: &Item, captions: &[Item]) -> Option<String> {
    const REACH: f64 = 44.0; // a caption further below than this belongs to something else
    let cx = it.x + it.w / 2.0;
    let bottom = it.y + it.h;
    captions
        .iter()
        .filter(|c| {
            let ccx = c.x + c.w / 2.0;
            let gap = c.y - bottom;
            gap >= -2.0
                && gap <= REACH
                && (ccx - cx).abs() <= it.w.max(28.0)
                && c.label.chars().count() <= MAX_NAME
                && !looks_like_a_reading(&c.label)
        })
        .min_by(|a, b| {
            let da = (a.y - bottom).abs() + (a.x + a.w / 2.0 - cx).abs() * 0.25;
            let db = (b.y - bottom).abs() + (b.x + b.w / 2.0 - cx).abs() * 0.25;
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|c| c.label.clone())
}

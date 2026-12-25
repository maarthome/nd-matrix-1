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
    let mut rows: Vec<String> = Vec::new();
    for (id, node) in &update.nodes {
        let Some(b) = node.bounds() else { continue };
        let label = node.label().unwrap_or_default();
        rows.push(format!(
            "    {{ \"id\": {:?}, \"role\": \"{:?}\", \"label\": \"{}\", \
             \"x\": {:.2}, \"y\": {:.2}, \"w\": {:.2}, \"h\": {:.2} }}",
            format!("{id:?}"),
            node.role(),
            escape(label),
            b.x0,
            b.y0,
            b.x1 - b.x0,
            b.y1 - b.y0,
        ));
    }

    println!("{{");
    println!("  \"image\": {{ \"w\": {}, \"h\": {} }},", w as i64, h as i64);
    println!("  \"controls\": [");
    println!("{}", rows.join(",\n"));
    println!("  ]");
    println!("}}");

    eprintln!("nord-panelshot: {} control(s) with geometry", rows.len());
}

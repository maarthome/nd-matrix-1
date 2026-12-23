//! `piano_filter_native`: the native piano note with and without its firmware Clav filter, as two
//! WAV files, for `tools/smp_iir_compare.py` (`docs/research/smp-iir-accelerator.md`).
//!
//! ```text
//! NS4_WAVE_TABLES=<OS update file> piano_filter_native --npno FILE --rocker 2 --rate 48000 \
//!     --off off.wav --on on.wav [--note 60] [--velocity 100] [--seconds 2]
//! ```
//! `off.wav` is the engine path with no timbre, `on.wav` the same note through the firmware
//! rocker filter; the filter is linear, so their spectral ratio is its response.

use nord_core::cbin::piano_preset::timbre_of_raw;
use nord_core::piano::clav_filter::{self, ClavTable};
use nord_core::piano::{NpnoSound, PianoLayer, PianoTimbre};
use nord_tools::wav_io::write_wav;
use std::sync::Arc;

/// The env var naming the OS update file the table is read from.
const WAVE_TABLES_ENV: &str = "NS4_WAVE_TABLES";

struct Note {
    rate: f32,
    note: u8,
    velocity: u8,
    seconds: f32,
}

/// Renders the note, releasing it at 75 % so the tail decays to silence inside the file.
fn render(
    sound: &Arc<NpnoSound>,
    n: &Note,
    rocker: Option<u8>,
    table: Option<&Arc<ClavTable>>,
) -> [Vec<f32>; 2] {
    let mut layer = PianoLayer::new(n.rate);
    layer.set_sound(Some(sound.clone()));
    if let Some(raw) = rocker {
        layer.timbre = timbre_of_raw(raw);
        layer.timbre_rocker = Some(raw);
        layer.set_firmware_piano_timbre(true);
        layer.set_clav_table(table.cloned());
    } else {
        layer.timbre = PianoTimbre::Off;
    }
    let frames = (n.rate * n.seconds) as usize;
    let mut out = [Vec::with_capacity(frames), Vec::with_capacity(frames)];
    layer.note_on(n.note, n.velocity);
    for i in 0..frames {
        if i == frames / 2 {
            layer.note_off(n.note);
        }
        let [l, r] = layer.render_frame();
        out[0].push(l);
        out[1].push(r);
    }
    out
}

fn run(args: &[String]) -> Result<(), String> {
    let value = |k: &str| {
        args.iter()
            .position(|a| a == k)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let need = |k: &str| value(k).ok_or_else(|| format!("missing {k}"));
    let number =
        |k: &str, d: f32| value(k).map_or(Ok(d), |v| v.parse().map_err(|e| format!("{k}: {e}")));
    let bytes = std::fs::read(need("--npno")?).map_err(|e| e.to_string())?;
    let sound = Arc::new(NpnoSound::from_npno_bytes(&bytes)?);
    let rocker: u8 = need("--rocker")?
        .parse()
        .map_err(|e| format!("--rocker: {e}"))?;
    let n = Note {
        rate: number("--rate", 48_000.0)?,
        note: number("--note", 60.0)? as u8,
        velocity: number("--velocity", 100.0)? as u8,
        seconds: number("--seconds", 4.0)?,
    };
    // without the table the filter would silently not run
    let table = clav_filter::load(std::env::var(WAVE_TABLES_ENV).ok().as_deref())?
        .ok_or_else(|| format!("{WAVE_TABLES_ENV} must name an OS update file"))?;
    for (key, rocker) in [("--off", None), ("--on", Some(rocker))] {
        let [l, r] = render(&sound, &n, rocker, Some(&table));
        std::fs::write(need(key)?, write_wav(&[l, r], n.rate as u32)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn main() -> std::process::ExitCode {
    match run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_synthetic_note_renders_the_same_without_a_table() {
        let sound = Arc::new(NpnoSound::new_synthetic("t", 60, &[0.25; 4096], 48_000.0));
        let n = Note {
            rate: 48_000.0,
            note: 60,
            velocity: 100,
            seconds: 0.05,
        };
        let off = render(&sound, &n, None, None);
        assert_eq!(off[0].len(), 2400);
        assert!(off[0].iter().any(|v| *v != 0.0));
        // a synthetic sound has no file class, so the rocker filter does not engage
        assert_eq!(render(&sound, &n, Some(2), None)[0].len(), 2400);
    }

    #[test]
    fn missing_arguments_are_named() {
        assert_eq!(run(&[]), Err("missing --npno".into()));
    }
}

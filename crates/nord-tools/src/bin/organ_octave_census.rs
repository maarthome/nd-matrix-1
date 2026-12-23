//! `organ_octave_census <backup.ns4b> [--out FILE]`: programs of a backup whose organ Octave Shift
//! the key zone limits (`docs/research/organ-octave-limit.md`).

use nord_core::cbin::{CbinFile, Ns4BackupArchive};
use nord_core::engine::Stage4Engine;
use nord_tools::fx_defaults_census::{parse_cli, Cli};
use nord_tools::organ_octave_census::limited_layers;
use std::fs::File;

/// The arguments are those of `fx_defaults_census`; its messages name that binary.
fn cli(args: &[String]) -> Result<Cli, String> {
    parse_cli(args).map_err(|e| e.replace("fx_defaults_census", "organ_octave_census"))
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cli = cli(&args)?;
    let archive = Ns4BackupArchive::open(&cli.backup).map_err(|e| e.to_string())?;
    let mut file = File::open(&cli.backup).map_err(|e| e.to_string())?;
    let mut csv = "program,layer,stored,limited\n".to_string();
    for e in archive.entries_with_ext(".ns4p") {
        let bytes = archive
            .read_entry(&mut file, &e.name)
            .map_err(|x| x.to_string())?;
        let prog = CbinFile::parse(&bytes)
            .and_then(|c| c.decode_program())
            .map_err(|x| format!("{}: {x}", e.name))?;
        for (layer, stored, limited) in limited_layers(&mut Stage4Engine::new(48_000.0), &prog) {
            let name = e.name.replace("Program/", "");
            let layer = ["A", "B"][usize::from(layer)];
            csv.push_str(&format!("{name},{layer},{stored},{limited}\n"));
        }
    }
    match cli.out {
        Some(f) => std::fs::write(f, csv).map_err(|e| e.to_string())?,
        None => print!("{csv}"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_usage_message_names_this_binary() {
        let e = cli(&[]).err().unwrap();
        assert!(e.contains("organ_octave_census <backup.ns4b>"), "{e}");
    }
}

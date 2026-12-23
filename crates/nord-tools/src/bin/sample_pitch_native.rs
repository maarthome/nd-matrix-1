//! Native side of the `SAMPLES` pitch census (`nord_tools::sample_pitch`,
//! `tools/sample_pitch_census.py`).
//!
//! ```text
//! sample_pitch_native <backup.ns4b> <out dir> [--keys 36,60,84] [--velocity V] [--only S] [--limit N]
//! ```
//!
//! Writes `<out>/progs/*.ns4p`, `<out>/sounds/*.nsmp4` and one JSON line per (program, sample) in
//! `<out>/cases.jsonl`. The output is vendor-derived: keep it out of the repository (D20, D128).

use nord_core::cbin::{CbinFile, Ns4BackupArchive};
use nord_tools::full_census::{slug, sounding_mask};
use nord_tools::sample_pitch::{bind_stand_in, case, distinct, sample_refs, zones};
use nord_tools::sweep_load::{flag, load_sounds, PianoCache, SynthCache};
use serde_json::json;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The command line.
struct Options {
    backup: String,
    out: PathBuf,
    keys: Vec<u8>,
    velocity: u8,
    limit: usize,
    only: Option<String>,
}

fn options(args: &[String]) -> Result<Options, String> {
    let usage = "usage: sample_pitch_native <backup.ns4b> <out dir> [--keys 36,60,84] \
                 [--velocity V] [--only S] [--limit N]";
    let Some([backup, out]) = args.get(1..3) else {
        return Err(usage.into());
    };
    Ok(Options {
        backup: backup.clone(),
        out: PathBuf::from(out),
        keys: flag(args, "--keys").map_or_else(
            || vec![36, 60, 84],
            |v| v.split(',').filter_map(|k| k.trim().parse().ok()).collect(),
        ),
        velocity: flag(args, "--velocity")
            .and_then(|v| v.parse().ok())
            .unwrap_or(100),
        limit: flag(args, "--limit")
            .and_then(|v| v.parse().ok())
            .unwrap_or(usize::MAX),
        only: flag(args, "--only").map(|s| s.to_string()),
    })
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    let Options {
        backup: path,
        out,
        keys,
        velocity,
        limit,
        only,
    } = options(&args)?;
    let io = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
    for d in ["progs", "sounds"] {
        std::fs::create_dir_all(out.join(d)).map_err(|e| io(&out, e))?;
    }
    let archive = Ns4BackupArchive::open(&path).map_err(|e| e.to_string())?;
    let mut file = File::open(&path).map_err(|e| e.to_string())?;
    let names: Vec<String> = archive
        .entries_with_ext(".ns4p")
        .iter()
        .map(|e| e.name.clone())
        .filter(|n| only.as_ref().is_none_or(|s| n.contains(s)))
        .collect();
    let lines = out.join("cases.jsonl");
    let mut index = File::create(&lines).map_err(|e| io(&lines, e))?;
    let (mut programs, mut cases) = (0usize, 0usize);
    for name in names {
        if programs >= limit {
            break;
        }
        let bytes = archive
            .read_entry(&mut file, &name)
            .map_err(|e| e.to_string())?;
        let prog = CbinFile::parse(&bytes)
            .and_then(|c| c.decode_program())
            .map_err(|e| format!("{name}: {e}"))?;
        let named = archive.resolve_program_sounds(&prog);
        let refs = sample_refs(&prog, &named, sounding_mask(&prog));
        let samples = distinct(&refs);
        if samples.is_empty() {
            continue;
        }
        programs += 1;
        let slugged = slug(&name);
        let program = out.join("progs").join(format!("{slugged}.ns4p"));
        std::fs::write(&program, &bytes).map_err(|e| io(&program, e))?;
        let (mut pianos, mut synths) = (PianoCache::new(), SynthCache::new());
        for (i, sample) in samples.iter().enumerate() {
            let bound = bind_stand_in(&refs, sample);
            load_sounds(&archive, &mut file, &bound, &mut pianos, &mut synths);
            let sound = out.join("sounds").join(format!("{}.nsmp4", slug(sample)));
            if !sound.exists() {
                let data = archive
                    .read_entry(&mut file, sample)
                    .map_err(|e| e.to_string())?;
                std::fs::write(&sound, data).map_err(|e| io(&sound, e))?;
            }
            let keys: Vec<_> = keys
                .iter()
                .map(|&k| case(&prog, &bound, &synths, k, velocity))
                .collect();
            let zones = synths.get(sample).and_then(Option::as_deref).map(zones);
            let line = json!({
                "slug": slugged, "stand_in": i, "samples": samples.len(),
                "program": program, "sample": sound, "keys": keys, "zones": zones,
            });
            writeln!(index, "{line}").map_err(|e| io(&lines, e))?;
            cases += 1;
        }
    }
    println!(
        "{programs} programs, {cases} cases written to {}",
        out.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_read_the_paths_and_fall_back_to_the_census_defaults() {
        let args = |v: &[&str]| v.iter().map(ToString::to_string).collect::<Vec<_>>();
        let got = options(&args(&["x", "bank.ns4b", "out"])).expect("parsed");
        assert_eq!((got.backup.as_str(), got.velocity), ("bank.ns4b", 100));
        assert_eq!(
            (got.keys, got.limit, got.only),
            (vec![36, 60, 84], usize::MAX, None)
        );
        let got = options(&args(&["x", "b", "o", "--keys", "48, 72", "--limit", "2"])).unwrap();
        assert_eq!((got.keys, got.limit), (vec![48, 72], 2));
        assert!(options(&args(&["x", "b"])).is_err());
    }
}

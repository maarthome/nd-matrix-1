//! `fx_same_input --work W --out DIR [--fx-on NAME,NAME] [--split SLUG,SLUG]
//! [--offset-db DB] [--piano-offset-db DB]`: for every census program with one sounding source and
//! effects, feeds the oracle's effects-off audio through the native rack of that program and
//! writes `DIR/<slug>.wav` at the oracle's scale. `W` is a `tools/lle_full_census.py` work
//! directory. With `--split`, writes instead a work directory with one variant of each named
//! program per effect kind, or with `--split-amp SLUG,SLUG` one per amp setting (`AMP_VARIANTS`) and `amp_saw`, the amp on a saw with its own dry program (rendered by the
//! caller).
//! Driven by `tools/lle_fx_same_input.py`.

use nord_core::cbin::{CbinFile, ProgramDecoded};
use nord_core::render_opts::FirmwareOptions;
use nord_tools::full_census::{
    amp_variant_bytes, dry_program_bytes, fx_with, only_effects_bytes, saw_layer_a_bytes,
    single_source, transfer, AMP_VARIANTS, EFFECT_KINDS,
};
use nord_tools::sweep_load::build_engine_at;
use nord_tools::wav_io::{read_wav, write_wav};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Median dry level gap of the census, native minus oracle (**ASSUMED** as the scale between the
/// two): firmware routing and the piano oracle, of the run of 2026-12-22. A later census moves
/// them (D1486 lowered the native piano level), so `lle_fx_same_input.py --census-csv` passes the
/// medians of its own run.
const OFFSETS: Offsets = Offsets {
    routing: 10.55,
    piano: 8.5,
};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Offsets {
    routing: f32,
    piano: f32,
}

/// [`OFFSETS`] with the values of `--offset-db` and `--piano-offset-db`, where given.
fn offsets_of(args: &[String]) -> Result<Offsets, String> {
    let mut out = OFFSETS;
    for (flag, slot) in [
        ("--offset-db", &mut out.routing),
        ("--piano-offset-db", &mut out.piano),
    ] {
        if let Some(i) = args.iter().position(|a| a == flag) {
            *slot = args
                .get(i + 1)
                .and_then(|v| v.parse::<f32>().ok())
                .filter(|v| v.is_finite())
                .ok_or(format!("{flag} needs a level in dB"))?;
        }
    }
    Ok(out)
}

fn program(path: &str) -> Result<ProgramDecoded, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    CbinFile::parse(&bytes)
        .and_then(|c| c.decode_program())
        .map_err(|e| format!("{path}: {e}"))
}

/// The options of `--fx-on`. `synth_cab` and `no_synth_cab` (the synth units' own amp cabinet, on
/// by default) are not `full_census::fx_with` names, so they are taken here; the cabinet also
/// needs `NS4_WAVE_TABLES`.
fn options_of(names: &str) -> Result<FirmwareOptions, String> {
    let (cab, rest): (Vec<&str>, Vec<&str>) = names
        .split(',')
        .partition(|n| matches!(*n, "synth_cab" | "no_synth_cab"));
    let mut fx = fx_with(&rest.join(","))?;
    fx.synth_cab &= !cab.contains(&"no_synth_cab");
    Ok(FirmwareOptions {
        fx,
        ..FirmwareOptions::default()
    })
}

/// The row's native transfer, `None` when it does not qualify.
fn render(
    work: &Path,
    out: &Path,
    row: &Value,
    options: &FirmwareOptions,
    offsets: Offsets,
) -> Result<Option<Value>, String> {
    let text = |k: &str| row[k].as_str().unwrap_or_default();
    let (slug, fx) = (text("slug"), text("fx"));
    let oracle = work.join("lle").join(format!("{slug}.dry.wav"));
    if fx.is_empty() || !oracle.exists() {
        return Ok(None);
    }
    let wet = program(text("program"))?;
    let Some(layer) = single_source(&wet) else {
        return Ok(None);
    };
    let bytes = std::fs::read(&oracle).map_err(|e| e.to_string())?;
    let (channels, rate) = read_wav(&bytes)?;
    let right = channels.get(1).unwrap_or(&channels[0]);
    let input: Vec<[f32; 2]> = channels[0]
        .iter()
        .zip(right)
        .map(|(&l, &r)| [l, r])
        .collect();
    let engine = |p: &ProgramDecoded| {
        let (pianos, synths) = (HashMap::new(), HashMap::new());
        let refs = Default::default();
        build_engine_at(rate as f32, p, &refs, &pianos, &synths, options)
    };
    let dry = program(text("dry_program"))?;
    let piano_only = row["engines"] == json!(["piano"]);
    let offset = if piano_only {
        offsets.piano
    } else {
        offsets.routing
    };
    let frames = match transfer(&mut engine(&dry), &mut engine(&wet), layer, &input, offset) {
        Ok(f) => f,
        Err(e) => return Ok(Some(json!({"slug": slug, "error": e}))),
    };
    let (l, r): (Vec<f32>, Vec<f32>) = frames.iter().map(|f| (f[0], f[1])).unzip();
    let wav = out.join(format!("{slug}.wav"));
    std::fs::write(wav, write_wav(&[l, r], rate)).map_err(|e| e.to_string())?;
    Ok(Some(
        json!({"slug": slug, "fx": fx, "engines": row["engines"], "layer": layer}),
    ))
}

/// The effect kinds on in an `fx` cell such as `org:amp,rvb`.
fn kinds_in(fx: &str) -> Vec<&'static str> {
    let on = |kind: &str| {
        fx.split(' ').any(|b| {
            b.split(':')
                .nth(1)
                .unwrap_or("")
                .split(',')
                .any(|k| k == kind)
        })
    };
    EFFECT_KINDS.into_iter().filter(|k| on(k)).collect()
}

/// Name suffix, program bytes and, when the input differs from the source program's, the
/// effects-off program that has to be rendered for it.
type Variant = (&'static str, Vec<u8>, Option<Vec<u8>>);

/// The variants of one program: per effect kind it has on, with only that kind, or with `amp`
/// per amp setting and the amp on a saw.
fn variants(bytes: &[u8], fx: &str, amp: bool) -> Result<Vec<Variant>, String> {
    if !amp {
        return kinds_in(fx)
            .into_iter()
            .map(|k| Ok((k, only_effects_bytes(bytes, &[k])?, None)))
            .collect();
    }
    let mut out = AMP_VARIANTS
        .into_iter()
        .map(|v| Ok((v, amp_variant_bytes(bytes, v)?, None)))
        .collect::<Result<Vec<Variant>, String>>()?;
    let saw = saw_layer_a_bytes(bytes)?;
    let wet = amp_variant_bytes(&saw, AMP_VARIANTS[0])?;
    out.push(("amp_saw", wet, Some(dry_program_bytes(&saw)?)));
    Ok(out)
}

/// Writes the [`variants`] of each of `slugs` into the census layout under `out` (the oracle's
/// dry audio copied beside each that shares its input).
fn split(work: &Path, out: &Path, slugs: &[&str], amp: bool) -> Result<(), String> {
    let (progs, lle) = (out.join("progs"), out.join("lle"));
    std::fs::create_dir_all(&progs).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&lle).map_err(|e| e.to_string())?;
    let index = std::fs::read_to_string(work.join("index.jsonl")).map_err(|e| e.to_string())?;
    let mut rows = String::new();
    for line in index.lines() {
        let row: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
        let slug = row["slug"].as_str().unwrap_or_default().to_string();
        if !slugs.contains(&slug.as_str()) {
            continue;
        }
        let path = row["program"].as_str().unwrap_or_default();
        let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        for (kind, one, dry) in variants(&bytes, row["fx"].as_str().unwrap_or_default(), amp)? {
            let name = format!("{slug}.{kind}");
            let file = progs.join(format!("{name}.ns4p"));
            std::fs::write(&file, one).map_err(|e| e.to_string())?;
            let mut new = row.clone();
            if let Some(dry) = dry {
                let file = progs.join(format!("{name}.dry.ns4p"));
                std::fs::write(&file, dry).map_err(|e| e.to_string())?;
                new["dry_program"] = json!(file.display().to_string());
            } else {
                std::fs::copy(
                    work.join("lle").join(format!("{slug}.dry.wav")),
                    lle.join(format!("{name}.dry.wav")),
                )
                .map_err(|e| e.to_string())?;
            }
            new["slug"] = json!(name);
            new["fx"] = json!(format!("one:{kind}"));
            new["program"] = json!(file.display().to_string());
            if kind != "rvb" {
                new["reverb_type"] = Value::Null;
            }
            rows.push_str(&format!("{new}\n"));
        }
    }
    std::fs::write(out.join("index.jsonl"), rows).map_err(|e| e.to_string())
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .map(PathBuf::from)
            .ok_or(format!(
                "usage: fx_same_input --work W --out DIR (no {flag})"
            ))
    };
    let (work, out) = (value("--work")?, value("--out")?);
    for (flag, amp) in [("--split", false), ("--split-amp", true)] {
        if let Ok(slugs) = value(flag) {
            let slugs = slugs.display().to_string();
            return split(&work, &out, &slugs.split(',').collect::<Vec<_>>(), amp);
        }
    }
    let on = value("--fx-on").map(|v| v.display().to_string());
    let options = options_of(on.as_deref().unwrap_or(""))?;
    let offsets = offsets_of(&args)?;
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let index = std::fs::read_to_string(work.join("index.jsonl")).map_err(|e| e.to_string())?;
    let mut rows = String::new();
    for line in index.lines() {
        let row: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
        if let Some(done) = render(&work, &out, &row, &options, offsets)? {
            rows.push_str(&format!("{done}\n"));
        }
    }
    let count = rows.lines().count();
    std::fs::write(out.join("index.jsonl"), rows).map_err(|e| e.to_string())?;
    println!("{count} programs rendered to {}", out.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_offsets_default_to_the_constants_and_take_the_flags() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(offsets_of(&[]).unwrap(), OFFSETS);
        let both = offsets_of(&args(&["--offset-db", "10.1", "--piano-offset-db", "0.8"]));
        assert_eq!(
            both.unwrap(),
            Offsets {
                routing: 10.1,
                piano: 0.8
            }
        );
        assert!(offsets_of(&args(&["--piano-offset-db"])).is_err());
    }

    #[test]
    fn synth_cab_is_on_unless_turned_off_beside_other_switches() {
        assert!(options_of("").unwrap().fx.synth_cab);
        let on = options_of("compressor_first,synth_cab").unwrap().fx;
        assert!(on.synth_cab && on.compressor_first);
        let off = options_of("compressor_first,no_synth_cab").unwrap().fx;
        assert!(!off.synth_cab && off.compressor_first);
        assert!(options_of("synth_cabs").is_err());
    }

    #[test]
    fn an_amp_split_has_one_variant_per_amp_setting() {
        let mut p = ProgramDecoded::default();
        p.synth.fx_a.amp_enabled = true;
        let bytes = p.to_cbin_file(1, 2).unwrap().to_bytes();
        let names = |amp| {
            let got = variants(&bytes, "syn1:amp", amp).unwrap();
            got.into_iter().map(|v| v.0).collect::<Vec<_>>()
        };
        assert_eq!(names(true)[..4], AMP_VARIANTS);
        assert_eq!(names(true)[4..], ["amp_saw"]);
        assert_eq!(names(false), ["amp"]);
    }

    #[test]
    fn the_kinds_of_every_block_are_listed_once_in_chain_order() {
        assert_eq!(kinds_in("syn1:rvb,amp syn2:rvb"), ["amp", "rvb"]);
        assert!(kinds_in("").is_empty());
    }
}

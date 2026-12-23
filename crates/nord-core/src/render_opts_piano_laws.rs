//! The Dyn Comp and Soft Release switches of the shared firmware options
//! (`--firmware-piano-dyn-comp-law`, `--firmware-piano-soft-release`, D1281). Both opt-in and in
//! no bundle; plain field writes, safe between blocks.

use crate::engine::Stage4Engine;

/// Applies both switches to both piano layers.
pub fn apply_piano_laws(engine: &mut Stage4Engine, dyn_comp_law: bool, soft_release: bool) {
    for piano in [&mut engine.piano_a, &mut engine.piano_b] {
        piano.firmware_dyn_comp_law = dyn_comp_law;
        piano.firmware_soft_release = soft_release;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render_opts::FirmwareOptions;

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn the_flags_are_off_in_every_bundle() {
        for o in [
            FirmwareOptions::default(),
            FirmwareOptions::firmware_all(),
            FirmwareOptions::legacy_all(),
        ] {
            assert!(!o.piano_dyn_comp_law && !o.piano_soft_release);
        }
    }

    #[test]
    fn each_flag_reaches_both_layers_on_its_own() {
        for (flag, law, soft, label) in [
            (
                "--firmware-piano-dyn-comp-law",
                true,
                false,
                "piano-dyn-comp-law",
            ),
            (
                "--firmware-piano-soft-release",
                false,
                true,
                "piano-soft-release",
            ),
        ] {
            let o = FirmwareOptions::from_args(&args(&[flag])).unwrap();
            assert!(o.summary().contains(label), "{label}");
            for exact in [false, true] {
                let mut e = Stage4Engine::new(48_000.0);
                if exact {
                    o.apply_exact(&mut e);
                } else {
                    o.apply_to(&mut e);
                }
                for p in [&e.piano_a, &e.piano_b] {
                    let got = (p.firmware_dyn_comp_law, p.firmware_soft_release);
                    assert_eq!(got, (law, soft), "{flag} {exact}");
                }
            }
        }
    }
}

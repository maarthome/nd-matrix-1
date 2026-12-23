//! The piano level-law switches of the shared firmware options (`--firmware-piano-dyn-comp-law`,
//! `--firmware-piano-soft-release`, D1293; `--firmware-piano-extra-mute` and
//! `--firmware-piano-harpsichord-touch`). All opt-in and in no bundle; plain field writes, safe
//! between blocks.

use crate::engine::Stage4Engine;
use crate::render_opts::FirmwareOptions;

/// Applies the switches to both piano layers.
pub fn apply_piano_laws(engine: &mut Stage4Engine, options: &FirmwareOptions) {
    for piano in [&mut engine.piano_a, &mut engine.piano_b] {
        piano.firmware_dyn_comp_law = options.piano_dyn_comp_law;
        piano.firmware_soft_release = options.piano_soft_release;
        piano.firmware_extra_mute = options.piano_extra_mute;
        piano.firmware_harpsichord_touch = options.piano_harpsichord_touch;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            assert!(!o.piano_extra_mute && !o.piano_harpsichord_touch);
        }
    }

    #[test]
    fn each_flag_reaches_both_layers_on_its_own() {
        let cases = [
            ("--firmware-piano-dyn-comp-law", "piano-dyn-comp-law"),
            ("--firmware-piano-soft-release", "piano-soft-release"),
            ("--firmware-piano-extra-mute", "piano-extra-mute"),
            (
                "--firmware-piano-harpsichord-touch",
                "piano-harpsichord-touch",
            ),
        ];
        for (index, (flag, label)) in cases.into_iter().enumerate() {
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
                    let got = [
                        p.firmware_dyn_comp_law,
                        p.firmware_soft_release,
                        p.firmware_extra_mute,
                        p.firmware_harpsichord_touch,
                    ];
                    assert_eq!(got, std::array::from_fn(|i| i == index), "{flag} {exact}");
                }
            }
        }
    }
}

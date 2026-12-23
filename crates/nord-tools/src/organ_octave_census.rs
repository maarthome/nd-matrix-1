//! Census of the programs whose organ or piano Octave Shift the key zone limits
//! (`organ_octave_census` binary, `docs/research/organ-octave-limit.md`): the programs
//! `--organ-octave-limit` and `--piano-octave-limit` change.
//!
//! The program is loaded into the engine; a layer counts when a scene switches it on and the
//! shift it plays differs between the switch off and on. Numbers and program names only (D20, D128).

use nord_core::cbin::ProgramDecoded;
use nord_core::engine::zone_octave::octave_limits;
use nord_core::engine::{FirmwareRouting, Stage4Engine};
use nord_core::morph::LayerId;

/// `(layer, stored shift, limited shift)` of every organ and piano layer the limit changes
/// (layers 0, 1 organ A, B; 2, 3 piano A, B).
pub fn limited_layers(engine: &mut Stage4Engine, prog: &ProgramDecoded) -> Vec<(u8, i8, i8)> {
    engine.set_firmware_routing(FirmwareRouting::On);
    engine.apply_program(prog);
    let on = engine.scene.scene_1_mask | engine.scene.scene_2_mask;
    let stored = [
        engine.organ_a.octave_shift,
        engine.organ_b.octave_shift,
        engine.piano_a.octave_shift,
        engine.piano_b.octave_shift,
    ];
    [
        LayerId::OrganA,
        LayerId::OrganB,
        LayerId::PianoA,
        LayerId::PianoB,
    ]
    .into_iter()
    .zip(stored)
    .enumerate()
    .filter(|(i, _)| on & (1 << i) != 0)
    .filter_map(|(i, (layer, stored))| {
        let range = engine
            .program_routing()
            .zone_range(layer, &engine.split_router.splits);
        let (lo, hi) = octave_limits(range);
        let limited = stored.clamp(lo, hi);
        (limited != stored).then_some((i as u8, stored, limited))
    })
    .collect()
}

/// One CSV line `program,layer,stored,limited`; the name is quoted when it needs it (RFC 4180).
pub fn csv_row(program: &str, layer: u8, stored: i8, limited: i8) -> String {
    let name = if program.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", program.replace('"', "\"\""))
    } else {
        program.to_string()
    };
    let layer = ["organ-A", "organ-B", "piano-A", "piano-B"][usize::from(layer & 3)];
    format!("{name},{layer},{stored},{limited}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_with_a_comma_or_a_quote_stays_one_field() {
        assert_eq!(
            csv_row("Bank B/Dual.ns4p", 1, 2, 1),
            "Bank B/Dual.ns4p,organ-B,2,1\n"
        );
        assert_eq!(csv_row("Solo, Whl", 0, 2, 1), "\"Solo, Whl\",organ-A,2,1\n");
        assert_eq!(
            csv_row("The \"B\"", 0, 2, 1),
            "\"The \"\"B\"\"\",organ-A,2,1\n"
        );
    }

    #[test]
    fn a_piano_layer_outside_the_limit_is_listed_too() {
        let mut prog = ProgramDecoded::default();
        prog.piano.layer_b.enabled = true;
        prog.piano.layer_b.octave = -2;
        prog.global.section_enable_i = 0b010;
        prog.global.scene_1_mask = 1 << 3;
        let listed = limited_layers(&mut Stage4Engine::new(48_000.0), &prog);
        assert_eq!(listed, [(3, -2, -1)]);
    }

    #[test]
    fn only_a_shift_outside_the_zone_limit_is_listed() {
        let mut prog = ProgramDecoded::default();
        prog.organ.layer_a_enabled = true;
        prog.organ.layer_a_octave = 2;
        prog.global.section_enable_i = 0b100;
        prog.global.scene_1_mask = 1;
        let listed = |p: &ProgramDecoded| limited_layers(&mut Stage4Engine::new(48_000.0), p);
        assert_eq!(listed(&prog), [(0, 2, 1)]);
        prog.organ.layer_a_octave = 1;
        assert!(listed(&prog).is_empty());
    }
}

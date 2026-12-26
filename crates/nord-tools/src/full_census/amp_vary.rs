//! One program with only its amp blocks, and copies that take one amp setting away each, so the
//! oracle and the native amp can be compared setting by setting (`fx-same-input.md` s7.3).

use super::{blocks, only_effects_bytes};
use nord_core::cbin::CbinFile;

/// Variant names: the amp as stored, with the three tone bands at 0 dB, with drive 0, and both.
pub const AMP_VARIANTS: [&str; 4] = ["amp", "amp_flat_eq", "amp_no_drive", "amp_flat_eq_no_drive"];

/// `bytes` of a `.ns4p` with every effect but the amps off and the amps changed as `variant`
/// ([`AMP_VARIANTS`]) names.
pub fn amp_variant_bytes(bytes: &[u8], variant: &str) -> Result<Vec<u8>, String> {
    if !AMP_VARIANTS.contains(&variant) {
        return Err(format!("unknown amp variant {variant:?}"));
    }
    let only = only_effects_bytes(bytes, &["amp"])?;
    let file = CbinFile::parse(&only).map_err(|e| e.to_string())?;
    let mut prog = file.decode_program().map_err(|e| e.to_string())?;
    for f in blocks(&mut prog).into_iter().filter(|f| f.amp_enabled) {
        if variant.contains("flat_eq") {
            (f.eq_treble_db, f.eq_mid_db, f.eq_bass_db) = (0.0, 0.0, 0.0);
        }
        if variant.contains("no_drive") {
            f.amp_drive = 0.0;
        }
    }
    Ok(prog
        .to_cbin_file_like(&file)
        .map_err(|e| e.to_string())?
        .to_bytes())
}

/// `bytes` with the oscillator of synth layer A set to the analog saw (category 0, wave 2), so
/// the same amp can be read on a tone where the program plays noise.
pub fn saw_layer_a_bytes(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let file = CbinFile::parse(bytes).map_err(|e| e.to_string())?;
    let mut prog = file.decode_program().map_err(|e| e.to_string())?;
    (prog.synth.layer_a.osc_category, prog.synth.layer_a.osc_wave) = (0, 2);
    Ok(prog
        .to_cbin_file_like(&file)
        .map_err(|e| e.to_string())?
        .to_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use nord_core::cbin::ProgramDecoded;

    #[test]
    fn the_saw_copy_changes_only_the_oscillator_of_layer_a() {
        let mut p = ProgramDecoded::default();
        (p.synth.layer_a.osc_category, p.synth.layer_a.osc_wave) = (0, 6);
        let bytes = p.to_cbin_file(1, 2).unwrap().to_bytes();
        let out = saw_layer_a_bytes(&bytes).unwrap();
        let back = CbinFile::parse(&out).unwrap().decode_program().unwrap();
        let a = &back.synth.layer_a;
        assert_eq!((a.osc_category, a.osc_wave), (0, 2));
        assert_eq!(out.len(), bytes.len());
    }

    #[test]
    fn each_variant_takes_only_its_setting_away() {
        let mut p = ProgramDecoded::default();
        p.synth.fx_a.amp_enabled = true;
        p.synth.fx_a.reverb_enabled = true;
        p.synth.fx_a.eq_treble_db = -15.0;
        p.synth.fx_a.amp_drive = 3.5433073;
        let bytes = p.to_cbin_file(1, 2).unwrap().to_bytes();
        let amp = |v: &str| {
            let out = amp_variant_bytes(&bytes, v).unwrap();
            let back = CbinFile::parse(&out).unwrap().decode_program().unwrap();
            assert!(back.synth.fx_a.amp_enabled && !back.synth.fx_a.reverb_enabled);
            (
                back.synth.fx_a.eq_treble_db,
                back.synth.fx_a.amp_drive > 0.0,
            )
        };
        assert_eq!(amp("amp"), (-15.0, true));
        assert_eq!(amp("amp_flat_eq"), (0.0, true));
        assert_eq!(amp("amp_no_drive"), (-15.0, false));
        assert_eq!(amp("amp_flat_eq_no_drive"), (0.0, false));
        assert!(amp_variant_bytes(&bytes, "amp_loud").is_err());
    }
}

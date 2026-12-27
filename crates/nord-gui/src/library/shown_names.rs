//! The piano and sample names of a sound that was loaded past this library (the plugin's own
//! loader decodes a restored project's banks).

use super::{short_name, BackupLibraryState};
use crate::panel::Stage4PanelState;
use nord_core::cbin::ProgramDecoded;

impl BackupLibraryState {
    /// Names the sounds of Piano A, B and Synth A, B, C: the entry picked by hand, else the one
    /// `program` names. Without an open library nothing is changed.
    pub fn name_sounds(
        &self,
        panel: &mut Stage4PanelState,
        program: Option<&ProgramDecoded>,
        picks: &[Option<String>; 5],
    ) {
        if !self.is_open() {
            return;
        }
        let refs = program
            .map(|p| self.resolve_refs(0, |a| a.resolve_program_sounds(p)))
            .unwrap_or_default();
        let named = [
            refs.piano_a,
            refs.piano_b,
            refs.synth_a,
            refs.synth_b,
            refs.synth_c,
        ];
        let mut names = named
            .into_iter()
            .zip(picks)
            .map(|(entry, pick)| pick.clone().or(entry))
            .map(|entry| entry.map(|e| short_name(&e).to_string()));
        let mut next = || names.next().flatten();
        panel.loaded_piano_name = next();
        panel.loaded_piano_b_name = next();
        panel.loaded_sample_name = next();
        panel.loaded_sample_bc_names = [next(), next()];
    }
}

#[cfg(test)]
mod tests {
    use super::super::support::build_synthetic_zip_stored;
    use super::*;
    use nord_core::cbin::nord_name_hash;

    #[test]
    fn the_program_and_the_hand_picks_name_the_sounds() {
        let meta = b"<backup file_version=\"1\" backup_format_version=\"1\" product_id=\"46\"/>";
        let zip = build_synthetic_zip_stored(&[
            ("meta.xml", meta),
            ("Piano/Grand/Test Grand.npno", b"x"),
        ]);
        let path = std::env::temp_dir().join(format!("ns4_names_{}.ns4b", std::process::id()));
        std::fs::write(&path, zip).expect("write");
        let mut lib = BackupLibraryState::new();
        let mut panel = Stage4PanelState::default();
        let mut program = ProgramDecoded::default();
        program.piano.layer_a.name_hash = nord_name_hash("Test Grand");
        let mut picks: [Option<String>; 5] = Default::default();
        lib.name_sounds(&mut panel, Some(&program), &picks);
        assert_eq!(panel.loaded_piano_name, None, "no library, no names");

        lib.open_backup_path(&path).expect("open");
        picks[1] = Some("Piano/Upright/Picked.npno".into());
        lib.name_sounds(&mut panel, Some(&program), &picks);
        let _ = std::fs::remove_file(&path);
        assert_eq!(panel.loaded_piano_name.as_deref(), Some("Test Grand"));
        assert_eq!(panel.loaded_piano_b_name.as_deref(), Some("Picked"));
        assert_eq!(panel.loaded_sample_name, None);
    }
}

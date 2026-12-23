//! Hold-decay rate words of a stroke: one per semitone, stored in the stroke record.
//!
//! VERIFIED (DPRNUM):
//! * record bytes `0x36..0x6E` hold 14 big-endian words. The loader copies them into a packed
//!   24-bit table (`0xC00AB230..0xC00AB28C`) and the note-on reads entry
//!   `min(root + 1 - note, 13)` as the rate word (`0xC00A90A0`): entry 0 is one semitone above
//!   the stroke root, entry 1 the root, entry 13 twelve below;
//! * the word is `F17` in Q23 (`F17 = word / 2^23`). No pitch ratio is computed at note-on, and
//!   tuning cents do not reach it (note 57 of Felt Upright plays 400 cents off its root's tuning
//!   and stores the entry unchanged);
//! * entry 1 equals `2^23 + s`, `s` the `i16` at byte `0x3C`, on all 14,461 factory normal and
//!   damper strokes; the other entries are within 1 of `-s * 2^((1 - k) / 12)` rounded, not
//!   always equal to it;
//! * check: `tools/arm_smp_slew_init.py rates` and `tests::factory_words_match_the_arm_runs`.
//!
//! The clamp at entry 13 is read from the listing; no factory note that far below its root
//! sounds (ASSUMED reachable only by a transposed keyboard).

/// First byte of the table in a stroke record.
const TABLE: usize = 0x36;
/// Entries of the table.
pub(super) const ENTRIES: usize = 14;

/// The table of one stroke record (at least `0x6E` bytes).
pub(super) fn parse(record: &[u8]) -> [u32; ENTRIES] {
    std::array::from_fn(|k| {
        let at = TABLE + 4 * k;
        u32::from_be_bytes([record[at], record[at + 1], record[at + 2], record[at + 3]])
    })
}

/// The rate word of `note` on a stroke with root key `root`. A note more than one semitone above
/// the root (no factory keymap has one) takes entry 0 (ASSUMED).
pub(super) fn word(table: &[u32; ENTRIES], root: u8, note: u8) -> u32 {
    let k = (i16::from(root) + 1 - i16::from(note)).clamp(0, ENTRIES as i16 - 1);
    table[k as usize]
}

#[cfg(test)]
mod tests {
    use super::super::NpnoLevel;
    use super::*;

    #[test]
    fn entries_are_big_endian_words_from_byte_0x36() {
        let mut record = [0u8; 0x76];
        for k in 0..ENTRIES {
            record[TABLE + 4 * k..TABLE + 4 * k + 4]
                .copy_from_slice(&(0x007F_FF00 + k as u32).to_be_bytes());
        }
        let table = parse(&record);
        assert_eq!((table[0], table[13]), (0x007F_FF00, 0x007F_FF0D));
    }

    #[test]
    fn the_index_counts_down_from_one_above_the_root() {
        let table: [u32; ENTRIES] = std::array::from_fn(|k| k as u32);
        for (note, want) in [(61, 0), (60, 1), (59, 2), (48, 13), (40, 13), (63, 0)] {
            assert_eq!(word(&table, 60, note), want, "note {note}");
        }
    }

    /// ARM rate words as `d` of `1 - d / 2^24` at velocity 100. Returns early without the factory
    /// bank (D20).
    #[test]
    fn factory_words_match_the_arm_runs() {
        let path = std::env::var_os("NS4_FACTORY_BACKUP")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../.reference/Nord Stage 4 Factory Restore RevK v1.66.ns4b")
            });
        if !path.is_file() {
            return;
        }
        let archive = crate::cbin::Ns4BackupArchive::open(&path).unwrap();
        let mut file = std::fs::File::open(&path).unwrap();
        type Runs = &'static [(u8, u32)];
        let cases: [(&str, Runs); 2] = [
            (
                "Piano/Upright/Felt Upright Lrg 6.2.npno",
                &[(57, 318), (58, 336), (61, 294)],
            ),
            (
                "Piano/Grand/Velvet Grand Med 6.1.npno",
                &[(57, 190), (58, 178), (61, 202)],
            ),
        ];
        for (name, runs) in cases {
            let m = NpnoLevel::parse(&archive.read_entry(&mut file, name).unwrap()).unwrap();
            for &(note, d) in runs {
                let main = *m.voices(note, 100).last().unwrap();
                assert_eq!(2 * (0x80_0000 - main.rate_word), d, "{name} {note}");
            }
        }
    }
}

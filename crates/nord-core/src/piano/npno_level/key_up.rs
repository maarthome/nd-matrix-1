//! Level and stroke record of the key-up (release) sample, as the firmware computes them at
//! note-off.
//!
//! VERIFIED (D1107): ARM runs of OS v1.66 (`tools/arm_piano_keyup.py --scenario plain --velocity v`),
//! 70 of 70 `F15` words on five factory sounds; routine `0xC00A1E00` (level) and the selector
//! `0xC00A22B0`. `docs/research/piano-release-level.md`.
//!
//! 1. `p` = record byte `0x33` of the note's own layer-0 stroke (stored at note-on).
//! 2. The key-up record is the layer-2 record with the largest threshold (byte `0x74`) at or below
//!    `q = p`; while `p` is above its byte `0x05`, `q += 5` (up to 249) and it is picked again.
//! 3. `F15 = level_q23(max(0, rec[0x5E] + 2 X - 2 b))`, `X = 5`, `b` the signed per-key byte at
//!    file offset `0x2B8`.
//!
//! The strike velocity is the only velocity input: note-off velocities 1 and 127 give the same words.

use super::super::level_q23::{level_q23, level_table};
use super::super::touch_curve::TouchCurve;
use super::{NpnoLevel, Stroke, POSITION_MAX};

/// `X` of the note-off level call. VERIFIED as the value in every run (default program settings);
/// ASSUMED constant: what writes it is not traced.
const KEY_UP_X: i32 = 5;
/// Position step of the selector's retry loop (VERIFIED: listing `0xC00A2664`).
const RETRY_STEP: u16 = 5;
/// Stroke layer of the key-up samples (`NPNO_STROKE_RELEASE`).
const KEY_UP_LAYER: u8 = 2;

impl NpnoLevel {
    /// `(record, F15 in Q23)` of the key-up sample for the note struck at `velocity`; `None` when
    /// the note is unmapped or its root has no key-up stroke.
    /// `soft`: Soft Release on, so `b` comes from `0x5CE` when the file has that data.
    pub fn key_up(
        &self,
        note: u8,
        velocity: u8,
        touch: TouchCurve,
        soft: bool,
    ) -> Option<(u16, u32)> {
        let velocity = velocity.clamp(1, 127);
        let main = self.pick(note, 0, u16::from(touch.velocity_position(velocity)))?;
        let limit = u16::from(main.floor);
        let mut position = limit;
        let mut record: &Stroke = self.pick(note, KEY_UP_LAYER, position)?;
        while limit > u16::from(record.limit) && position + RETRY_STEP <= POSITION_MAX {
            position += RETRY_STEP;
            record = self.pick(note, KEY_UP_LAYER, position)?;
        }
        let table = if soft && self.has_soft_release() {
            &self.facts.key_up_soft
        } else {
            &self.key_up_bytes
        };
        let b = i32::from(table[usize::from(note.min(127))]);
        let n = i32::from(record.offset) + 2 * KEY_UP_X - 2 * b;
        Some((record.index, level_q23(level_table(), n)))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{test_image, NpnoLevel, B_KEY_UP, RECORDS, RECORD_LEN};
    use super::*;
    use crate::cbin::Ns4BackupArchive;

    /// Main records `(offset, threshold, floor)` then key-up records `(offset, threshold, limit)`.
    fn model(main: &[(u8, u8)], key_up: &[(i16, u8, u8)], b: i8) -> NpnoLevel {
        let mut strokes: Vec<(u8, i16, u8)> = main.iter().map(|&(t, _)| (0, 0, t)).collect();
        strokes.extend(key_up.iter().map(|&(off, t, _)| (KEY_UP_LAYER, off, t)));
        let mut image = test_image(60, &strokes, 0);
        for (i, &(_, floor)) in main.iter().enumerate() {
            image[RECORDS + RECORD_LEN * i + 0x33] = floor;
        }
        for (i, &(_, _, limit)) in key_up.iter().enumerate() {
            image[RECORDS + RECORD_LEN * (main.len() + i) + 0x05] = limit;
        }
        image[B_KEY_UP + 60] = b as u8;
        NpnoLevel::parse(&image).unwrap()
    }

    #[test]
    fn a_record_whose_limit_is_below_the_note_position_is_skipped() {
        // Position 14 (velocity 110): record 0 (threshold 7) has limit 13, so 14, 19, 24.
        let m = model(&[(0, 0), (7, 14)], &[(-31, 7, 13), (-41, 22, 31)], -14);
        assert_eq!(m.key_up(60, 110, TouchCurve::Medium, false).unwrap().0, 3);
        // Velocity 127: position 0, record 0 is within its limit; n = -31 + 10 + 28 = 7.
        let (record, q) = m.key_up(60, 127, TouchCurve::Medium, false).unwrap();
        assert_eq!((record, q), (2, level_q23(level_table(), 7)));
    }

    #[test]
    fn no_key_up_stroke_means_no_level() {
        let m = model(&[(0, 0)], &[], 0);
        assert!(m.key_up(60, 100, TouchCurve::Medium, false).is_none());
        assert!(m.key_up(10, 100, TouchCurve::Medium, false).is_none());
    }

    /// Factory bank words; returns early without `.reference/` or `NS4_FACTORY_BACKUP` (D20).
    #[test]
    fn factory_sounds_reproduce_the_arm_key_up_words() {
        let path = std::env::var_os("NS4_FACTORY_BACKUP")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../.reference/Nord Stage 4 Factory Restore RevK v1.66.ns4b")
            });
        if !path.is_file() {
            return;
        }
        let archive = Ns4BackupArchive::open(&path).unwrap();
        let mut file = std::fs::File::open(&path).unwrap();
        type Words = &'static [(u8, u32)];
        let cases: [(&str, Words); 2] = [
            (
                "Piano/Grand/Velvet Grand Med 6.1.npno",
                &[
                    (100, 0x3F7F_FFFE),
                    (116, 0x3F7F_FFFE),
                    (117, 0x3F6C_1CEA),
                    (127, 0x3F6C_1CEA),
                ],
            ),
            (
                "Piano/Upright/Black Upright Med 6.1.npno",
                &[
                    (1, 0x3F7F_FFFE),
                    (100, 0x3F57_44FC),
                    (105, 0x3F3F_C886),
                    (116, 0x3F2E_DA68),
                ],
            ),
        ];
        for (name, words) in cases {
            let bytes = archive.read_entry(&mut file, name).unwrap();
            let m = NpnoLevel::parse(&bytes).unwrap();
            for &(velocity, word) in words {
                let (_, q) = m.key_up(60, velocity, TouchCurve::Medium, false).unwrap();
                assert_eq!(
                    (q as f32 / 8_388_608.0).to_bits(),
                    word,
                    "{name} {velocity}"
                );
            }
        }
    }

    /// ARM `F15` words (Q23) at note 60, velocity 90, String Res on (the default program), D1281.
    /// Velvet Grand is compared through `key_up`. For the other sounds the engine's record choice
    /// differs from the ARM's (open, OQ in `piano-dyncomp-soft-release.md`), so the two per-key
    /// tables are checked against the record offset the ARM used. Returns early without the
    /// factory bank (D20).
    #[test]
    fn factory_sounds_reproduce_the_arm_soft_release_words() {
        let path = std::env::var_os("NS4_FACTORY_BACKUP")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../../.reference/Nord Stage 4 Factory Restore RevK v1.66.ns4b")
            });
        if !path.is_file() {
            return;
        }
        let archive = Ns4BackupArchive::open(&path).unwrap();
        let mut file = std::fs::File::open(&path).unwrap();
        let mut load =
            |name: &str| NpnoLevel::parse(&archive.read_entry(&mut file, name).unwrap()).unwrap();
        const FULL: u32 = 8_388_607;

        let velvet = load("Piano/Grand/Velvet Grand Med 6.1.npno");
        for (velocity, off, soft) in [
            (40, FULL, 5_470_849),
            (90, FULL, 3_824_041),
            (127, 7_736_949, 3_070_410),
        ] {
            let word = |soft| {
                let touch = TouchCurve::Medium;
                velvet.key_up(60, velocity, touch, soft).unwrap().1
            };
            assert_eq!((word(false), word(true)), (off, soft), "{velocity}");
        }
        assert!(velvet.dyn_comp_eligible() && velvet.has_soft_release());

        // `(file, rec[0x5E] the ARM used, soft word, has data)`.
        for (name, offset, soft, data) in [
            (
                "Piano/Electric/EP1 Deep Timbre Lrg 6.1.npno",
                -50,
                1_703_416,
                true,
            ),
            ("Piano/Electric/Wurlitzer 1  6.3.npno", -41, 4_873_972, true),
            ("Piano/Grand/Bright Grand Sml 6.1.npno", -63, FULL, false),
        ] {
            let m = load(name);
            assert_eq!(m.has_soft_release(), data, "{name}");
            let table = if data {
                &m.facts.key_up_soft
            } else {
                &m.key_up_bytes
            };
            let q = |b: i8| level_q23(level_table(), offset + 2 * KEY_UP_X - 2 * i32::from(b));
            assert_eq!(
                (q(m.key_up_bytes[60]), q(table[60])),
                (FULL, soft),
                "{name}"
            );
        }
        assert!(!load("Piano/Clavinet/French Harpsi 1D  6.1.npno").dyn_comp_eligible());
    }

    #[test]
    fn the_key_up_opt_in_plays_the_record_the_firmware_picks_at_its_own_level() {
        let sfz = "<group> lokey=c4 hikey=b4 pitch_keycenter=60
<region> sample=n.wav
<region> sample=r.wav trigger=release
";
        let wav = crate::piano::tests::build_test_wav_i16(48_000, 261.63, 4096);
        let mut sound =
            crate::piano::NpnoSound::from_sfz_str("Key Up", sfz, |_| Ok(wav.clone())).unwrap();
        // Records 0 (main), 1 (unused) and 2 (key-up): the sound needs three strokes.
        let stroke = sound.strokes[0].clone();
        sound.strokes = vec![stroke; 3];
        let mut image = test_image(60, &[(0, 0, 0), (0, 0, 120), (KEY_UP_LAYER, -5, 0)], 0);
        image[RECORDS + RECORD_LEN * 2 + 0x05] = 255;
        sound.firmware_level = NpnoLevel::parse(&image).map(std::sync::Arc::new);
        let sound = std::sync::Arc::new(sound);
        let mut piano = crate::piano::PianoLayer::new(48_000.0);
        piano.set_sound(Some(sound));
        piano.firmware_key_up = true;
        piano.note_on(60, 20);
        piano.note_off(60);
        let key_up = piano.voices.iter().find(|v| v.is_release_sample).unwrap();
        // n = -5 + 10 - 0 = 5, independent of the soft note.
        let want = level_q23(level_table(), 5) as f32 / 8_388_608.0;
        assert_eq!(key_up.stroke_idx, Some(2));
        assert!((key_up.amp - want).abs() < 1e-5, "{} {want}", key_up.amp);
    }
}

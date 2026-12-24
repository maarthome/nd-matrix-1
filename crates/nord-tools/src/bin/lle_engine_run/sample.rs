//! `--sample FILE` of `lle_engine_run`: binds a library `.nsmp4` to every SAMPLE-flagged synth
//! layer of the recalled program (layer A, B or C) and feeds the ring of every SY voice with the
//! decoded stroke of the zone the ARM picked, the way the golden `sy-key` scenario feeds note 60 (`nord_lle::golden::fw`,
//! `docs/research/sample-sy-slots.md`, `docs/research/lle-sy-layers-measured.md`).
//!
//! The ARM has no storage model, so the firmware never loads the sample itself: this is the same
//! stand-in as `BindAtArm` (ASSUMED id 1 for every layer, the strokes of velocity 100).
//! The file is read at run time and never committed (D20).

use nord_core::cbin::{Nsmp4Instrument, SampleStroke, SampleZone};
use nord_core::sinc::pitch_law::zone_word;
use nord_lle::golden::fw::{NOTE, SAMPLE_BIND_TICK};
use nord_lle::sample_pcm::{ring_pcm, stroke_tail};
use nord_sharc::runner::live_sy::VOICES;
use nord_sharc::runner::pcm_feed::{PcmFeed, Zones};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Default)]
pub struct SampleOpts {
    /// `--sample FILE`: the stand-in `.nsmp4`.
    pub file: Option<PathBuf>,
    /// `--sample-bind-after TICK`: ARM tick of the bind (default [`SAMPLE_BIND_TICK`]).
    pub bind_after: Option<u64>,
    /// `--sample-sty`: also send the sample's `sty` DSP tables (`nord_lle::sample_sty`).
    pub sty: bool,
}

impl SampleOpts {
    /// Takes `flag` if it is a sample option: `Ok(false)` for any other.
    pub fn flag(
        &mut self,
        flag: &str,
        value: &mut dyn FnMut() -> Result<String, String>,
    ) -> Result<bool, String> {
        if flag == "--sample-sty" {
            self.sty = true;
            return Ok(true);
        }
        match flag {
            "--sample" => self.file = Some(value()?.into()),
            "--sample-bind-after" => {
                self.bind_after = Some(
                    value()?
                        .parse()
                        .map_err(|e| format!("--sample-bind-after: {e}"))?,
                )
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    pub fn is_set(&self) -> bool {
        self.file.is_some() || self.bind_after.is_some() || self.sty
    }

    /// The bind tick: the option, else the golden scenario's tick.
    pub fn tick(&self) -> u64 {
        self.bind_after.unwrap_or(SAMPLE_BIND_TICK)
    }

    /// The sample bytes, read now (`None` without `--sample`).
    pub fn read(&self) -> Result<Option<Vec<u8>>, String> {
        if self.file.is_none() && self.bind_after.is_some() {
            return Err("--sample-bind-after needs --sample".into());
        }
        if self.file.is_none() && self.sty {
            return Err("--sample-sty needs --sample".into());
        }
        self.file
            .as_ref()
            .map(|p| std::fs::read(p).map_err(|e| format!("{}: {e}", p.display())))
            .transpose()
    }
}

/// Velocity of the strokes fed. No factory sample has velocity layers (`sample-pitch-census.md`).
const VELOCITY: u8 = 100;

/// `(zone pitch word, a key of the zone)` of every distinct word at [`VELOCITY`]: the word is how
/// the SY side knows which zone the ARM picked for the key and the layer octave.
fn zone_keys(zones: &[SampleZone], strokes: &[SampleStroke]) -> Vec<(f32, u8)> {
    let mut out: Vec<(f32, u8)> = Vec::new();
    for z in zones {
        let stroke = strokes.iter().find(|s| s.stroke_id == z.stroke_id);
        let (Some(s), true) = (stroke, z.matches(z.key_low, VELOCITY)) else {
            continue;
        };
        // the rate floor of the native loader, so the words match the census
        let word = zone_word(i32::from(z.root_key), f64::from(s.sample_rate.max(8000)));
        if !out.iter().any(|(w, _)| w.to_bits() == word.to_bits()) {
            out.push((word, z.key_low));
        }
    }
    out
}

/// The ring frames of the stroke that serves `key`.
fn ring_of(sample: &[u8], key: u8) -> Result<Vec<f32>, String> {
    // the tail the ARM would send for this stroke (not one sample's words for every sample)
    let (c0, c1) = stroke_tail(sample, key, VELOCITY)?;
    ring_pcm(sample, key, VELOCITY, c0, c1)
}

/// One feed per SY voice (each has its own ring, and a layer B or C sounds on a voice above 0).
/// Voice 0 alone plays `fallback` before the ARM's zone word, as the single feed did.
fn voice_feeds(fallback: Vec<f32>, zones: Zones) -> Vec<PcmFeed> {
    let mut fallback = Some(fallback);
    (0..VOICES)
        .map(|v| {
            PcmFeed::new(v, fallback.take().unwrap_or_default()).with_zones(Arc::clone(&zones))
        })
        .collect()
}

/// Gives the `sy` chip the decoded strokes of `sample` as the rings of its voices: each ring
/// follows the zone word the ARM writes, so a layer with an octave shift plays its own zone's
/// recording (the stroke of note 60 stands in on voice 0 until there is a word). `Err` when the
/// sample does not decode or no chip is named `sy`.
pub fn feed_sy(chips: &mut [nord_lle::engine::ChipNode], sample: &[u8]) -> Result<(), String> {
    let inst = Nsmp4Instrument::parse(sample).map_err(|e| format!("{e:?}"))?;
    let zones: Zones = zone_keys(&inst.zones, &inst.strokes)
        .into_iter()
        .map(|(word, key)| Ok((word, ring_of(sample, key)?)))
        .collect::<Result<Vec<_>, String>>()?
        .into();
    if zones.is_empty() {
        return Err(format!("--sample: no zone at velocity {VELOCITY}"));
    }
    // a sample with no zone for note 60 is silent until the ARM's word
    let pcm = ring_of(sample, NOTE).unwrap_or_default();
    let mut fed = false;
    for c in chips.iter_mut().filter(|c| c.name == "sy") {
        let feeds = voice_feeds(pcm.clone(), Arc::clone(&zones));
        fed |= c.node.set_pcm_feeds(feeds);
    }
    if fed {
        Ok(())
    } else {
        Err("--sample needs an SY chip (SY/core1_sram.bin in the image directory)".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn take(o: &mut SampleOpts, f: &str, v: &str) -> Result<bool, String> {
        o.flag(f, &mut || Ok(v.to_string()))
    }

    #[test]
    fn flags_are_parsed_and_foreign_flags_left_alone() {
        let mut o = SampleOpts::default();
        assert!(!o.is_set());
        assert_eq!(take(&mut o, "--sample", "s.nsmp4"), Ok(true));
        assert_eq!(take(&mut o, "--sample-bind-after", "300"), Ok(true));
        assert_eq!(take(&mut o, "--ticks", "5"), Ok(false));
        assert!(take(&mut o, "--sample-bind-after", "x").is_err());
        assert!(o.is_set());
        assert_eq!(o.tick(), 300);
        assert_eq!(SampleOpts::default().tick(), SAMPLE_BIND_TICK);
    }

    #[test]
    fn a_bind_tick_without_a_file_is_refused_and_a_missing_file_names_itself() {
        let mut o = SampleOpts::default();
        assert_eq!(o.read(), Ok(None));
        o.bind_after = Some(1);
        assert!(o.read().is_err());
        let mut s = SampleOpts::default();
        assert_eq!(take(&mut s, "--sample-sty", "unused"), Ok(true));
        assert!(s.is_set() && s.read().unwrap_err().contains("--sample-sty"));
        o.file = Some("no/such.nsmp4".into());
        assert!(o.read().unwrap_err().contains("no/such.nsmp4"));
    }

    #[test]
    fn every_zone_has_its_own_word_and_a_key_of_its_own() {
        let zone = |root_key, key_low, stroke_id, vel_low| SampleZone {
            zone_index: 0,
            root_key,
            key_low,
            key_high: key_low + 11,
            vel_low,
            vel_high: 127,
            stroke_id,
        };
        let stroke = |stroke_id| SampleStroke {
            stroke_id,
            chunk_id: 11,
            payload_bytes: 0,
            root_key: 0,
            sample_rate: 35_000,
            channels: 1,
        };
        let zones = [
            zone(48, 42, 0, 1),
            zone(60, 54, 1, 1),
            // the same root and rate: one word
            zone(60, 66, 1, 1),
            // above the fed velocity, and a zone without its stroke
            zone(72, 78, 1, 101),
            zone(84, 90, 9, 1),
        ];
        let got = zone_keys(&zones, &[stroke(0), stroke(1)]);
        let word = |root| zone_word(root, 35_000.0).to_bits();
        let got: Vec<(u32, u8)> = got.iter().map(|(w, k)| (w.to_bits(), *k)).collect();
        assert_eq!(got, [(word(48), 42), (word(60), 54)]);
    }

    /// Needs the local images (`NS4_LLE_DIR`) with `arm/eeprom-octave.bin`, a program whose only
    /// sounding layer is a SAMPLE layer A an octave down, and `arm/sample-octave.nsmp4`, its
    /// sample with a zone rooted near key 48 that is tuned to its key. Prints `SKIPPED` without
    /// them (D20: none of it is committed). How to make them, with a factory program that
    /// qualifies: `docs/research/sample-pitch-census.md` s10.
    #[test]
    fn a_layer_an_octave_down_sounds_an_octave_below_the_key() {
        let Some((dir, eeprom, sample)) = std::env::var_os("NS4_LLE_DIR").and_then(|d| {
            let dir = PathBuf::from(d);
            let eeprom = std::fs::read(dir.join("arm/eeprom-octave.bin")).ok()?;
            let sample = dir.join("arm/sample-octave.nsmp4");
            sample.is_file().then_some((dir, eeprom, sample))
        }) else {
            eprintln!("SKIPPED: NS4_LLE_DIR without arm/eeprom-octave.bin and sample-octave.nsmp4");
            return;
        };
        let left = render(&dir, &eeprom, &sample);
        let (mag_48, best) = levels(&left);
        assert!(
            mag_48 > 0.5 * best,
            "key 60 on a layer at octave -1: the fundamental of note 48 (130.8 Hz) is not a main \
             component ({mag_48:.2} of {best:.2})"
        );
    }

    /// `(level at note 48, level of the strongest component)` from 40 to 1500 Hz, over 200 ms
    /// from 30 ms after the sound starts.
    fn levels(left: &[f64]) -> (f64, f64) {
        let rate = nord_sharc::audio_clock::FRAME_RATE_HZ;
        let on = left.iter().position(|x| x.abs() > 1e-4).expect("a sound");
        let seg = &left[on + (0.03 * rate) as usize..on + (0.23 * rate) as usize];
        // a Hann window, so a component does not leak into its neighbours
        let mag = |hz: f64| {
            let (mut re, mut im) = (0f64, 0f64);
            for (k, x) in seg.iter().enumerate() {
                let turn = std::f64::consts::TAU * k as f64;
                let y = x * (0.5 - 0.5 * (turn / seg.len() as f64).cos());
                let a = turn * hz / rate;
                re += y * a.cos();
                im += y * a.sin();
            }
            re.hypot(im)
        };
        let best = (40..=1500).map(|hz| mag(f64::from(hz))).fold(0.0, f64::max);
        let mag_48 = (129..=133).map(|hz| mag(f64::from(hz))).fold(0.0, f64::max);
        (mag_48, best)
    }

    /// The left channel of key 60: a run of the whole harness on a copy of `dir` whose EEPROM is
    /// `eeprom`.
    fn render(dir: &std::path::Path, eeprom: &[u8], sample: &std::path::Path) -> Vec<f64> {
        let tmp = std::env::temp_dir().join(format!("lle_sample_octave_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        for sub in ["arm", "FX", "PNO", "ORG", "SY"] {
            std::fs::create_dir_all(tmp.join(sub)).unwrap();
            for f in std::fs::read_dir(dir.join(sub)).unwrap() {
                let f = f.unwrap();
                if f.file_name() != "eeprom.bin" {
                    std::fs::copy(f.path(), tmp.join(sub).join(f.file_name())).unwrap();
                }
            }
        }
        std::fs::write(tmp.join("arm/eeprom.bin"), eeprom).unwrap();
        let wav = tmp.join("out.wav");
        let args = [
            "--dir",
            tmp.to_str().unwrap(),
            "--sample",
            sample.to_str().unwrap(),
            "--wav",
            wav.to_str().unwrap(),
            "--note-on",
            "2000:60:100",
            "--ticks",
            "8000",
            "--runs",
            "1",
            "--keep-boot-ports",
            "--volume",
            "127",
            "--fx-routing",
            "firmware",
        ];
        crate::run(&args.map(String::from)).unwrap();
        // float stereo after a 44 byte header: the left channel
        let bytes = std::fs::read(&wav).unwrap();
        let _ = std::fs::remove_dir_all(&tmp);
        bytes[44..]
            .as_chunks::<8>()
            .0
            .iter()
            .map(|c| f64::from(f32::from_le_bytes([c[0], c[1], c[2], c[3]])))
            .collect()
    }

    #[test]
    fn every_voice_is_fed_and_only_voice_zero_has_a_fallback() {
        let zones: Zones = Arc::new([(0.02, vec![1.0; 2])]);
        let feeds = voice_feeds(vec![9.0; 2], zones);
        assert_eq!(feeds.len(), VOICES as usize);
        for (v, f) in (0..).zip(&feeds) {
            assert_eq!((f.voice, f.zones.len()), (v, 1));
            assert_eq!(f.samples.is_empty(), v > 0, "voice {v}");
        }
    }

    #[test]
    fn feeding_without_an_sy_chip_is_an_error() {
        assert!(feed_sy(&mut [], &[0u8; 4]).is_err());
    }
}

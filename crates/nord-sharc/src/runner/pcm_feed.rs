//! Decoded PCM feed of the SY source ring (the unpacker bypassed): the library form of the
//! `pcm` command of `sharc-ref` (`src/bin/sharc_ref/pcm_ring.rs`, D150, D154), for the live SY
//! model. It keeps the 128 frame source ring of one voice filled ahead of the resampler read
//! position with consecutive stereo frames and adds the frames written to the unpacker credit word,
//! so the voice never calls the unpacker (and its ring is not overwritten).
//!
//! Provenance (the numbers are those of `pcm_ring.rs`):
//! - Ring base `DM(rec + 0x31)`, 128 frames, interleaved left / right words: `VERIFIED`
//!   (`sy-smp-audio.md` s3).
//! - Read position `DM(rec + 0x2B) >> 25` is the ring frame index: `VERIFIED` for the initial
//!   value (frame 125), `EMPIRICAL` that it advances with the resampler read index.
//! - Keeping 96 frames written ahead: `EMPIRICAL` (D154, `sample-gaps.md`).
//! - The credit word `rec + 0x10` takes the frames written (listing `0x20A5`): `VERIFIED`; the
//!   firmware subtracts 128 per ring pass: `EMPIRICAL` (D154).

use std::sync::Arc;

use crate::core::Core;

use super::live_sy::{REC_BASE, REC_STRIDE};

/// Ring frames of the SY source ring.
pub const RING_FRAMES: i64 = 128;
/// Default frames kept written ahead of the read position.
pub const DEFAULT_AHEAD: i64 = 96;
/// The pair block of voices 0 and 1 (one block per two voices, [`ZONE_STRIDE`] apart); words 8
/// and 9 are the zone pitch words of its voices. VERIFIED: the words the ARM sends there are those
/// of the sample's zones (`sample-pitch-census.md` s1, `tools/sample_pitch_census.py`).
const ZONE_BLOCK: u32 = 0x9219E;
const ZONE_STRIDE: u32 = 22;
/// The word the ARM boot writes to every voice (0.05): no zone yet. VERIFIED (same census).
const UNITY_WORD: u32 = 0x3D4C_CCCD;

/// DM address of the zone pitch word of SY voice `voice`.
pub fn zone_word_address(voice: u32) -> u32 {
    ZONE_BLOCK + ZONE_STRIDE * (voice / 2) + 8 + voice % 2
}
const RING_BASE_FIELD: u32 = 0x31;
const PHASE_FIELD: u32 = 0x2B;
const CREDIT_FIELD: u32 = 0x10;

/// The strokes of a sample by zone pitch word, shared by the feeds of its voices.
pub type Zones = Arc<[(f32, Vec<f32>)]>;

/// Per-voice feed state.
#[derive(Debug, Clone)]
pub struct PcmFeed {
    pub voice: u32,
    /// Interleaved left / right frames (`2 * frames` values), ring scaled.
    pub samples: Vec<f32>,
    /// `(zone pitch word, frames)` of the sample's zones: the ring takes the stroke of the word
    /// the ARM wrote for the voice, `samples` while there is none ([`PcmFeed::with_zones`]).
    pub zones: Zones,
    /// Source frames written so far.
    pub written: i64,
    /// Unwrapped read position in source frames.
    pub pos: i64,
    last_idx: Option<i64>,
    pub ahead: i64,
}

impl PcmFeed {
    pub fn new(voice: u32, samples: Vec<f32>) -> Self {
        Self {
            voice,
            samples,
            zones: Arc::new([]),
            written: 0,
            pos: 0,
            last_idx: None,
            ahead: DEFAULT_AHEAD,
        }
    }

    /// Follows the zone the ARM picks (key and layer octave): the ring takes the stroke whose
    /// zone word is nearest to the voice's on the pitch (log) scale, because a fine tune or
    /// Unison scales the word. ASSUMED for a tune of exactly +-50 cents between two zones a
    /// semitone apart, where either could be meant.
    pub fn with_zones(mut self, zones: Zones) -> Self {
        self.zones = zones;
        self
    }

    /// The frames of the zone word `bits`: a stroke of `zones`, else `samples`.
    fn stroke(&self, bits: u32) -> &[f32] {
        let word = f32::from_bits(bits);
        if bits == UNITY_WORD || !(word.is_normal() && word > 0.0) {
            return &self.samples;
        }
        let gap = |z: f32| (word / z).log2().abs();
        self.zones
            .iter()
            .min_by(|a, b| gap(a.0).total_cmp(&gap(b.0)))
            .map_or(&self.samples, |z| &z.1)
    }

    /// Advances the read position to ring frame `idx`; the source frames to write now.
    fn advance(&mut self, idx: i64) -> std::ops::Range<i64> {
        match self.last_idx {
            None => self.pos = idx - RING_FRAMES,
            Some(last) => self.pos += (idx - last).rem_euclid(RING_FRAMES),
        }
        self.last_idx = Some(idx);
        let from = self.written;
        let target = (self.pos + self.ahead).max(from);
        self.written = target;
        from..target
    }

    /// Left and right value of source frame `n` of `data` (zeros outside it).
    fn frame(data: &[f32], n: i64) -> (f32, f32) {
        let at = usize::try_from(n).ok().map(|n| 2 * n);
        at.and_then(|a| Some((*data.get(a)?, *data.get(a + 1)?)))
            .unwrap_or((0.0, 0.0))
    }

    /// Writes the next frames into the ring before an audio interrupt. A voice without a ring
    /// base yet (before its prepare state) is skipped.
    pub fn apply(&mut self, core: &mut Core) -> Result<(), String> {
        let bad = |a: u32| format!("pcm feed: bad address {a:#x}");
        let rec = REC_BASE + REC_STRIDE * self.voice;
        let base = core.dm_read(rec + RING_BASE_FIELD).map_err(bad)?;
        if base == 0 {
            return Ok(());
        }
        let idx = i64::from(core.dm_read(rec + PHASE_FIELD).map_err(bad)? >> 25);
        let new = self.advance(idx);
        let credit = new.end - new.start;
        let word = match self.zones.is_empty() {
            true => 0,
            false => core.dm_read(zone_word_address(self.voice)).map_err(bad)?,
        };
        let data = self.stroke(word);
        for n in new {
            let (l, r) = Self::frame(data, n);
            let slot = base + 2 * (n.rem_euclid(RING_FRAMES) as u32);
            core.dm_write(slot, l.to_bits()).map_err(bad)?;
            core.dm_write(slot + 1, r.to_bits()).map_err(bad)?;
        }
        if credit > 0 {
            let word = core.dm_read(rec + CREDIT_FIELD).map_err(bad)?;
            core.dm_write(
                rec + CREDIT_FIELD,
                (word as i32).wrapping_add(credit as i32) as u32,
            )
            .map_err(bad)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advance_tracks_wrap_and_writes_ahead_once() {
        let mut f = PcmFeed::new(0, vec![0.0; 1000]);
        assert_eq!(f.advance(125), 0..93);
        assert_eq!(f.advance(127), 93..95);
        assert_eq!(f.advance(1), 95..97);
        assert_eq!(f.pos, 1);
        assert_eq!(f.advance(1), 97..97);
    }

    /// Voice 0 with a ring at `base` and the ARM's zone word `word`: one `apply`, the first
    /// ring frame written.
    fn first_frame(f: &mut PcmFeed, word: u32) -> (f32, f32) {
        let mut core = Core::new(&vec![0u8; 0x24_0000]);
        let (rec, base) = (REC_BASE, 0x9_6000);
        core.dm_write(rec + RING_BASE_FIELD, base).unwrap();
        core.dm_write(rec + PHASE_FIELD, 0).unwrap();
        core.dm_write(zone_word_address(f.voice), word).unwrap();
        // the first apply only takes the read position; the second writes
        f.apply(&mut core).unwrap();
        core.dm_write(rec + PHASE_FIELD, 40 << 25).unwrap();
        f.apply(&mut core).unwrap();
        let mut at = |i| f32::from_bits(core.dm_read(base + i).unwrap());
        (at(0), at(1))
    }

    #[test]
    fn the_ring_takes_the_stroke_of_the_zone_word_the_arm_wrote() {
        let strokes = || -> Zones {
            Arc::new([
                (0.04f32, vec![1.0; 512]),
                (0.02, vec![2.0; 512]),
                (0.01, vec![3.0; 512]),
            ])
        };
        let feed = || PcmFeed::new(0, vec![9.0; 512]).with_zones(strokes());
        assert_eq!(first_frame(&mut feed(), 0.02f32.to_bits()), (2.0, 2.0));
        // a fine tune scales the word: the nearest zone, on the pitch (log) scale
        let fine = 0.01f32 * 2f32.powf(40.0 / 1200.0);
        assert_eq!(first_frame(&mut feed(), fine.to_bits()), (3.0, 3.0));
        // above the geometric mean of 0.01 and 0.02 but below their midpoint: the log scale picks
        // 0.02, a linear distance would pick 0.01
        assert_eq!(first_frame(&mut feed(), 0.0146f32.to_bits()), (2.0, 2.0));
        // no zone word yet (boot value, or nothing): the default stroke
        for none in [UNITY_WORD, 0] {
            assert_eq!(first_frame(&mut feed(), none), (9.0, 9.0));
        }
        let mut plain = PcmFeed::new(0, vec![9.0; 512]);
        assert_eq!(first_frame(&mut plain, 0.02f32.to_bits()), (9.0, 9.0));
        assert_eq!(zone_word_address(3), 0x9219E + 22 + 9);
    }

    #[test]
    fn frames_outside_the_data_are_zero() {
        let f = PcmFeed::new(0, vec![1.0, 2.0, 3.0, 4.0]);
        assert_eq!(PcmFeed::frame(&f.samples, 1), (3.0, 4.0));
        assert_eq!(PcmFeed::frame(&f.samples, 2), (0.0, 0.0));
        assert_eq!(PcmFeed::frame(&f.samples, -1), (0.0, 0.0));
    }
}

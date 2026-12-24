//! The ARM's synth voice pool (`--synth-fw-voice-pool`, `docs/research/synth-voice-pool.md`):
//! layers A, B and C share the voices, and a full pool gives up the oldest released note.

use super::*;
use std::sync::atomic::{AtomicU64, Ordering};

/// VERIFIED: ARM harness, v1.66: the three Synth layers share 48 voices, 16 on each of three DSP
/// targets, and unison adds none (`tools/arm_voice_pool.py`).
pub const SYNTH_POOL_VOICES: usize = 48;

/// Which voice goes first is the smaller value: released before held, then the older note-on.
/// VERIFIED: ARM harness, whatever the pitch, the layer or the order of the releases.
pub(crate) type VictimRank = (bool, u64);

/// The next voice age. One count for the process, so the ages of different layers compare
/// whichever path started the note (engine, arpeggiator or a direct `note_on`). Only the order
/// within one engine matters, which other engines counting in between do not change.
pub(super) fn next_born() -> u64 {
    static NOTE_ONS: AtomicU64 = AtomicU64::new(1);
    NOTE_ONS.fetch_add(1, Ordering::Relaxed)
}

impl SynthLayer {
    /// Switches the pool law on or off. Allocation free: the storage always holds
    /// [`SYNTH_POOL_VOICES`]; voices past the new limit end.
    pub fn set_fw_voice_pool(&mut self, on: bool) {
        self.fw_voice_pool = on;
        let limit = self.voice_limit();
        for voice in &mut self.voices[limit..] {
            voice.active = false;
            voice.gate = false;
        }
    }

    /// Slots a note of this layer may take.
    pub(super) fn voice_limit(&self) -> usize {
        if self.fw_voice_pool {
            SYNTH_POOL_VOICES
        } else {
            MAX_SYNTH_VOICES
        }
    }

    /// Voices that still sound. ASSUMED: a voice whose envelope has ended is free. The ARM
    /// harness has no DSP to report that back.
    pub(crate) fn sounding_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

    /// The sounding voice this layer gives up first, with its slot.
    pub(crate) fn pool_victim(&self) -> Option<(VictimRank, usize)> {
        let sounding = self.voices.iter().enumerate().filter(|(_, v)| v.active);
        sounding.map(|(i, v)| ((v.gate, v.born), i)).min()
    }

    /// Ends the voice in `slot` for a note of another layer (the ARM's key status `0x0c`).
    /// ASSUMED: a cut without a fade; what the DSP does with the status is not traced.
    pub(crate) fn kill_voice(&mut self, slot: usize) {
        self.voices[slot].active = false;
        self.voices[slot].gate = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pooled() -> SynthLayer {
        let mut synth = SynthLayer::new(48_000.0);
        synth.set_fw_voice_pool(true);
        synth
    }

    fn notes(synth: &SynthLayer) -> Vec<u8> {
        synth.active_voices().map(|(_, n, _, _)| n).collect()
    }

    #[test]
    fn one_layer_holds_the_whole_pool() {
        let mut synth = pooled();
        for n in 0..48 {
            synth.note_on(24 + n, 90);
        }
        assert_eq!(synth.sounding_voices(), SYNTH_POOL_VOICES);
        synth.set_fw_voice_pool(false);
        assert_eq!(synth.sounding_voices(), MAX_SYNTH_VOICES);
        // switching never resizes the storage (the plugin switches on the audio thread)
        assert_eq!(synth.voices.len(), SYNTH_POOL_VOICES);
    }

    #[test]
    fn a_full_pool_takes_the_oldest_held_note_whatever_its_pitch() {
        let mut synth = pooled();
        for n in (24..72).rev() {
            synth.note_on(n, 90);
        }
        synth.note_on(90, 90);
        assert!(!notes(&synth).contains(&71) && notes(&synth).contains(&24));
    }

    #[test]
    fn released_notes_go_first_by_note_on_age_not_release_order() {
        let mut synth = pooled();
        for n in 24..72 {
            synth.note_on(n, 90);
        }
        synth.note_off(40);
        synth.note_off(30);
        synth.note_on(90, 90);
        assert!(!notes(&synth).contains(&30) && notes(&synth).contains(&40));
    }

    #[test]
    fn a_struck_again_key_takes_a_new_voice() {
        let mut synth = pooled();
        for _ in 0..3 {
            synth.note_on(60, 90);
            synth.note_off(60);
        }
        assert_eq!(notes(&synth), [60, 60, 60]);
    }
}

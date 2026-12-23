//! The voice limit the three Synth layers share under `--synth-fw-voice-pool`
//! (`synth/voice_pool.rs`).

use super::*;
use crate::synth::SYNTH_POOL_VOICES;

impl Stage4Engine {
    /// Before a Synth note-on: one note-on count for the three layers, so voice ages compare.
    pub(super) fn sync_synth_note_clocks(&mut self) {
        let now = self
            .synth_a
            .note_clock
            .max(self.synth_b.note_clock)
            .max(self.synth_c.note_clock);
        for layer in [&mut self.synth_a, &mut self.synth_b, &mut self.synth_c] {
            layer.note_clock = now;
        }
    }

    /// Cuts what the three layers sound beyond the pool, oldest released first. Runs before each
    /// chunk, so a key press is limited before its first sample. Allocation free.
    pub(super) fn limit_synth_pool(&mut self) {
        let layers = [&mut self.synth_a, &mut self.synth_b, &mut self.synth_c];
        if !layers.iter().any(|l| l.fw_voice_pool) {
            return;
        }
        while layers.iter().map(|l| l.sounding_voices()).sum::<usize>() > SYNTH_POOL_VOICES {
            let victim = layers
                .iter()
                .enumerate()
                .filter_map(|(i, l)| l.pool_victim().map(|(rank, slot)| (rank, i, slot)))
                .min();
            let Some((_, i, slot)) = victim else {
                return;
            };
            layers[i].kill_voice(slot);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAYERS: [LayerId; 3] = [LayerId::SynthA, LayerId::SynthB, LayerId::SynthC];

    fn sounding(e: &Stage4Engine) -> [usize; 3] {
        [&e.synth_a, &e.synth_b, &e.synth_c].map(|l| l.sounding_voices())
    }

    fn chord(pool: bool, keys: u8) -> Stage4Engine {
        let mut e = Stage4Engine::new(48_000.0);
        for layer in [&mut e.synth_a, &mut e.synth_b, &mut e.synth_c] {
            layer.set_fw_voice_pool(pool);
        }
        for note in 0..keys {
            for id in LAYERS {
                e.layer_note_on(id, 36 + note, 90, NoteRoute::Global, 1.0);
            }
        }
        e.render_frame();
        e
    }

    #[test]
    fn three_layers_share_the_pool_and_lose_the_oldest_note() {
        let e = chord(true, 17);
        assert_eq!(sounding(&e), [16, 16, 16]);
        for layer in [&e.synth_a, &e.synth_b, &e.synth_c] {
            assert!(layer.active_voices().all(|(_, n, _, _)| n != 36));
        }
    }

    #[test]
    fn without_the_switch_each_layer_keeps_its_own_sixteen() {
        assert_eq!(sounding(&chord(false, 16)), [16, 16, 16]);
        assert_eq!(sounding(&chord(true, 16)), [16, 16, 16]);
    }
}

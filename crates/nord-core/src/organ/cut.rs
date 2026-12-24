//! All Sound Off for an organ layer.

use super::*;

impl OrganLayer {
    /// Releases every key and drops what would still ring: key click, percussion and the rotary
    /// and scanner delay lines. No allocation.
    pub(crate) fn cut_voices(&mut self) {
        for note in 0..128u8 {
            self.note_off(note);
        }
        self.click_env = 0.0;
        self.click_bp_state = [0.0; 2];
        self.percussion_env = 0.0;
        self.rotary_horn_buf.fill(0.0);
        self.rotary_drum_buf.fill(0.0);
        self.scanner_buffer.fill(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cut_voices_releases_every_key_and_the_click() {
        let mut o = OrganLayer::new(48_000.0);
        o.note_on(60);
        o.note_on(64);
        o.cut_voices();
        assert_eq!(o.active_key_count, 0);
        assert_eq!(o.click_env, 0.0);
    }
}

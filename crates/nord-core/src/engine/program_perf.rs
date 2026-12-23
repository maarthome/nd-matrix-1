//! Applies the program's KB Hold and pitch stick switches (opt-in, `--program-performance`).
//!
//! Spec: `docs/specs/midi-and-control.md`, evidence `docs/research/program-performance.md`.

use super::*;

const SYNTH: [LayerId; 3] = [LayerId::SynthA, LayerId::SynthB, LayerId::SynthC];

impl Stage4Engine {
    /// Sets the pitch stick routing, the Synth bend ranges and the Synth KB Hold state from the
    /// loaded program while [`Stage4Engine::program_performance`] is set. Allocation free.
    ///
    /// A layer holds when the program's KB Hold is on and the layer follows it (the engine's
    /// `kb_hold_exclude` is the negated layer switch).
    pub(super) fn apply_program_performance(&mut self) {
        if !self.program_performance || !self.routing.loaded {
            return;
        }
        let f = self.routing.performance;
        let p = &mut self.pedals.pstick;
        p[..2].fill(f.organ_pstick);
        p[2..4].copy_from_slice(&f.piano_pstick);
        p[4..].copy_from_slice(&f.synth_pstick);
        for (i, synth) in [&mut self.synth_a, &mut self.synth_b, &mut self.synth_c]
            .into_iter()
            .enumerate()
        {
            synth.perf.kb_hold = f.kb_hold;
            synth.perf.kb_hold_exclude = !f.synth_hold_layer[i];
        }
        for (i, layer) in SYNTH.into_iter().enumerate() {
            let index = usize::from(f.synth_range_index[i]).min(PSTICK_RANGE_LIST.len() - 1);
            // refreshes the bend routing of every layer
            self.set_pstick_range(layer, PSTICK_RANGE_LIST[index]);
        }
    }

    /// Switches the program performance state on or off. Turning it on applies the loaded
    /// program at once; turning it off leaves the state as it is.
    pub fn set_program_performance(&mut self, on: bool) {
        self.program_performance = on;
        self.apply_program_performance();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cbin::program_perf::PerformanceFlags;
    use crate::cbin::ProgramDecoded;

    fn program() -> ProgramDecoded {
        let mut prog = ProgramDecoded::default();
        prog.global.performance = PerformanceFlags {
            organ_pstick: true,
            piano_pstick: [true, false],
            synth_pstick: [false, true, true],
            synth_range_index: [8, 1, 7],
            kb_hold: true,
            synth_hold_layer: [true, false, true],
        };
        prog
    }

    #[test]
    fn off_by_default_a_program_changes_nothing() {
        let mut e = Stage4Engine::new(48_000.0);
        let before = (e.pedals.pstick, e.pedals.pstick_range);
        e.apply_program(&program());
        assert_eq!((e.pedals.pstick, e.pedals.pstick_range), before);
        assert!(!e.synth_a.perf.kb_hold);
    }

    #[test]
    fn on_a_program_sets_pstick_range_and_hold() {
        let mut e = Stage4Engine::new(48_000.0);
        e.set_program_performance(true);
        e.apply_program(&program());
        assert_eq!(
            e.pedals.pstick,
            [true, true, true, false, false, true, true]
        );
        assert_eq!(e.pstick_range_semitones(LayerId::SynthA), -12);
        assert_eq!(e.pstick_range_semitones(LayerId::SynthC), 12);
        assert!(e.synth_a.perf.kb_hold && !e.synth_a.perf.kb_hold_exclude);
        assert!(e.synth_b.perf.kb_hold_exclude);
    }

    #[test]
    fn undo_and_live_recall_bring_the_pitch_stick_back() {
        let mut e = Stage4Engine::new(48_000.0);
        e.set_program_performance(true);
        e.apply_program(&program());
        let first = (e.pedals.pstick, e.pedals.pstick_range);
        let mut state = e.capture_state();
        let mut other = program();
        other.global.performance = PerformanceFlags::default();
        other.global.performance.synth_pstick = [false; 3];
        e.apply_program(&other);
        let second = (e.pedals.pstick, e.pedals.pstick_range);
        assert_ne!(first, second);
        // Undo / Redo on the audio thread swaps, Live recall applies.
        e.swap_state(&mut state, StateMask::ALL);
        assert_eq!((e.pedals.pstick, e.pedals.pstick_range), first);
        e.swap_state(&mut state, StateMask::ALL);
        assert_eq!((e.pedals.pstick, e.pedals.pstick_range), second);
        e.apply_state(state);
        assert_eq!((e.pedals.pstick, e.pedals.pstick_range), first);
    }

    #[test]
    fn off_a_recall_leaves_the_pitch_stick_alone() {
        let mut e = Stage4Engine::new(48_000.0);
        let mut state = e.capture_state();
        e.pedals.pstick = [true; 7];
        e.swap_state(&mut state, StateMask::ALL);
        assert_eq!(e.pedals.pstick, [true; 7]);
        e.apply_state(state);
        assert_eq!(e.pedals.pstick, [true; 7]);
    }

    #[test]
    fn switching_on_after_the_load_applies_the_loaded_program() {
        let mut e = Stage4Engine::new(48_000.0);
        e.apply_program(&program());
        e.set_program_performance(true);
        assert!(e.synth_c.perf.kb_hold);
    }
}

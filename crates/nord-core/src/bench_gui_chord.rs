//! The held chord of an `ns4 bench --gui` run and its key churn ([`crate::bench_gui`]).

use crate::bench::KEY_RANGE;
use std::collections::VecDeque;

/// The held chord of a churn run: which key to release and which free key to press next.
pub(crate) struct Chord {
    pub(crate) held: VecDeque<u8>,
    cursor: u8,
}

impl Chord {
    /// `keys` consecutive notes from 36, moved down so the top stays on the 88-key keybed.
    pub(crate) fn new(keys: u8) -> Self {
        let (lo, hi) = (*KEY_RANGE.start(), *KEY_RANGE.end());
        let keys = keys.min(hi - lo + 1);
        let first = 36u8.min(hi + 1 - keys).max(lo);
        Self {
            held: (first..first + keys).collect(),
            cursor: first + keys - 1,
        }
    }

    /// Oldest held key released (if any) and the next key not held pressed, cycling the keybed.
    pub(crate) fn churn(&mut self) -> (Option<u8>, u8) {
        let released = self.held.pop_front();
        let (lo, hi) = (*KEY_RANGE.start(), *KEY_RANGE.end());
        let span = hi - lo + 1;
        let mut n = self.cursor;
        loop {
            n = lo + (n - lo + 1) % span;
            if !self.held.contains(&n) {
                break;
            }
        }
        self.cursor = n;
        self.held.push_back(n);
        (released, n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn churn_releases_a_held_key_and_presses_a_free_one_inside_the_keybed() {
        assert!(Chord::new(0).held.is_empty());
        for keys in [1u8, 10, 87, 88] {
            let mut c = Chord::new(keys);
            assert!(c.held.iter().all(|k| KEY_RANGE.contains(k)), "{keys} keys");
            assert_eq!(c.held.len(), usize::from(keys));
            for _ in 0..200 {
                let before = c.held.clone();
                let (off, on) = c.churn();
                assert!(off.is_some());
                if let Some(k) = off {
                    assert!(before.contains(&k), "released a key that was not held");
                }
                assert!(KEY_RANGE.contains(&on));
                let others: Vec<_> = before.iter().filter(|&&k| Some(k) != off).collect();
                assert!(!others.contains(&&on), "pressed a key that is already held");
                assert_eq!(c.held.len(), usize::from(keys));
            }
        }
    }
}

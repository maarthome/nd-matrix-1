//! What the routing hook reaches in each call, so the bus may run the other passes side by side
//! ([`nord_sharc::runner::audio_bus::PassHook`]).
use super::Hook;

/// The bit of node `n` in a hook mask; a node past bit 63 cannot be named, so all of them.
fn node_bit(n: usize) -> u64 {
    u32::try_from(n)
        .ok()
        .and_then(|n| 1u64.checked_shl(n))
        .unwrap_or(u64::MAX)
}

impl Hook {
    /// The SY frame a synth core is fed, and at FX core 1 everything delivered to the FX cores:
    /// the SMP units and the words each wire kept in its `after`.
    pub(super) fn reads_before(&self, node: usize) -> u64 {
        let mut mask = 0;
        if let Some(sy) = &self.sy {
            if sy.rings.iter().any(|r| r.0 == node) {
                mask |= node_bit(sy.sy);
            }
        }
        if self.fx[0] == Some(node) && !self.wires.is_empty() {
            let smp = self.smp.as_ref().map(|s| s.smp);
            mask |= self
                .wires
                .iter()
                .map(|w| w.node)
                .chain(smp)
                .chain(self.fx[1])
                .fold(0, |m, n| m | node_bit(n));
        }
        mask
    }

    /// The window writes into PNO core 2 and FX core 2's return into FX core 1.
    pub(super) fn writes_after(&self, node: usize) -> u64 {
        let mut mask = 0;
        if let Some((from, to)) = self.alias {
            if node == from {
                mask |= node_bit(to);
            }
        }
        if let [Some(fx1), Some(fx2)] = self.fx {
            if node == fx2 {
                mask |= node_bit(fx1);
            }
        }
        mask
    }
}

#[cfg(test)]
mod tests {
    use super::super::sy::{self, Ring, SyFeed};
    use super::super::Levels;
    use super::*;

    /// Node order of the engine: pno1 0, pno2 1, org1 2, org2 3, sy 4, smp 5, fx1 6, fx2 7.
    #[test]
    fn the_hook_names_what_each_call_reaches() {
        let ring = |dest: usize| {
            let (dest, ..) = sy::CONSUMERS[dest];
            Ring {
                dest,
                pair: 0,
                halves: Default::default(),
            }
        };
        let hook = Hook {
            wires: Vec::new(),
            sy: Some(SyFeed {
                sy: 4,
                rings: vec![(1, ring(0))],
            }),
            smp: None,
            alias: Some((0, 1)),
            fx: [Some(6), Some(7)],
            levels: Levels::default(),
        };
        assert_eq!(hook.reads_before(1), 1 << 4, "the SY frame");
        assert_eq!(hook.reads_before(6), 0, "no wires, nothing delivered");
        assert_eq!(hook.writes_after(0), 1 << 1, "the window writes");
        assert_eq!(hook.writes_after(7), 1 << 6, "the FX2 return");
        assert_eq!(hook.writes_after(4), 0);
        assert_eq!((node_bit(3), node_bit(64)), (8, u64::MAX));
    }
}

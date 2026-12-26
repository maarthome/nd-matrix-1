//! A narrow hook that really moves data between nodes: the threaded bus must give the single
//! thread output ([`super::tick`] holds the node fixture).
use super::tick::tests::{bus, SEEN};
use super::{BusNode, PassHook};

/// Copies what nodes 1 and 2 last produced into node 4 before its pass, the SY pitch link
/// shape; `before_touches` is what the test says.
struct Copy(fn(usize) -> u64);

impl PassHook for Copy {
    fn before(&mut self, node: usize, nodes: &mut [Box<dyn BusNode>]) {
        if node != 4 {
            return;
        }
        for from in [1, 2] {
            let seen = nodes[from].port_output(SEEN).first().map_or(0.0, |f| f[0]);
            nodes[4].write_dm(SEEN, &[(0.125 * seen).to_bits()]);
        }
    }
    fn before_touches(&self, node: usize) -> u64 {
        (self.0)(node)
    }
    fn after_writes(&self, _: usize) -> u64 {
        0
    }
}

#[test]
fn a_narrow_hook_that_moves_data_gives_the_single_thread_output() {
    let run = |threads, touches: Option<fn(usize) -> u64>| {
        let mut b = bus(threads);
        if let Some(t) = touches {
            b.set_link_hook(Some(Box::new(Copy(t))));
        }
        b.run(200).unwrap();
        (b.host.clone(), b.node_levels.clone())
    };
    let honest: fn(usize) -> u64 = |n| if n == 4 { 1 << 1 | 1 << 2 } else { 0 };
    let serial = run(1, Some(honest));
    assert_ne!(serial, run(1, None), "the copied words reach the host");
    for threads in [2, 4, 6] {
        assert_eq!(run(threads, Some(honest)), serial, "{threads} threads");
    }
    // a footprint that hides what the hook reads lets node 4 copy stale words
    assert_ne!(run(4, Some(|_| 0)), serial);
}

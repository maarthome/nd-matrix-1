//! A counting engine double for the backend tests.

use super::BlockEngine;
use nord_core::lle_io::{LleEvent, LleInput, LleTelemetry, TelemetrySnapshot};
use std::sync::{Arc, Mutex};

/// Frame `k` is `(k, -k)`; it stops producing after `limit` frames.
pub(crate) struct Ramp {
    pub next: u64,
    pub limit: u64,
    pub fail_at_limit: bool,
    pub seen: Arc<Mutex<Vec<LleEvent>>>,
}

impl Ramp {
    pub(crate) fn new(limit: u64) -> Self {
        Self {
            next: 0,
            limit,
            fail_at_limit: false,
            seen: Arc::default(),
        }
    }
}

impl LleInput for Ramp {
    fn handle_event(&mut self, event: LleEvent) {
        self.seen.lock().unwrap().push(event);
    }
}

impl LleTelemetry for Ramp {
    fn fill_telemetry(&self, out: &mut TelemetrySnapshot) {
        out.frame = self.next as u32;
    }
}

impl BlockEngine for Ramp {
    fn render_block(&mut self, left: &mut [f32], right: &mut [f32]) -> usize {
        let n = (self.limit - self.next).min(left.len() as u64) as usize;
        for i in 0..n {
            left[i] = (self.next + i as u64) as f32;
            right[i] = -left[i];
        }
        self.next += n as u64;
        n
    }

    fn fault(&self) -> Option<&str> {
        (self.fail_at_limit && self.next >= self.limit).then_some("ramp ended")
    }
}

#[test]
fn the_ramp_stops_at_its_limit() {
    let mut r = Ramp::new(3);
    let (mut a, mut b) = ([0.0; 8], [0.0; 8]);
    assert_eq!(r.render_block(&mut a, &mut b), 3);
    assert_eq!((a[2], b[2], r.render_block(&mut a, &mut b)), (2.0, -2.0, 0));
}

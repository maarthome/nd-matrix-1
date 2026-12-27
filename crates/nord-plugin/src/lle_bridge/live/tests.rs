use super::super::{LleBridge, Stamped};
use super::support::Ramp;
use super::*;
use std::time::{Duration, Instant};

fn wait_for(what: impl Fn() -> bool) {
    let t = Instant::now();
    while !what() {
        assert!(t.elapsed() < Duration::from_secs(10), "timed out");
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn ends() -> (LleBridge, StampedEnds) {
    let mut b = LleBridge::active(64);
    let e = b.take_engine_ends().unwrap();
    (b, e)
}

fn read(b: &mut LiveBackend, n: usize) -> Vec<f32> {
    let mut out = vec![f32::NAN; n];
    b.read(n, |i, l, r| {
        assert_eq!(l, -r);
        out[i] = l;
    });
    out
}

#[test]
fn frames_arrive_in_order_after_the_prefill_and_none_is_dropped() {
    let (_b, e) = ends();
    let total = 3 * RING_FRAMES as u64;
    let mut live = LiveBackend::start(48_000, move || Ok(Ramp::new(total)), e).unwrap();
    wait_for(|| live.stats().frames >= PREFILL_FRAMES as u64);
    let mut got = Vec::new();
    while (got.len() as u64) < total {
        wait_for(|| {
            let ready = live.stats().frames - got.len() as u64;
            ready >= PREFILL_FRAMES as u64 || live.stats().frames == total
        });
        let ready = (live.stats().frames - got.len() as u64).min(512) as usize;
        // below the prefill a restart gives silence, so only full reads are kept
        got.extend(read(&mut live, ready));
    }
    assert!(got.iter().enumerate().all(|(i, v)| *v == i as f32));
    assert_eq!(live.stats().state, LiveState::Running);
}

#[test]
fn a_starved_ring_gives_silence_and_counts_it() {
    let (_b, e) = ends();
    let mut live =
        LiveBackend::start(48_000, move || Ok(Ramp::new(PREFILL_FRAMES as u64 - 1)), e).unwrap();
    wait_for(|| live.stats().frames == PREFILL_FRAMES as u64 - 1);
    assert_eq!(read(&mut live, 16), vec![0.0; 16]);
    assert_eq!(live.stats().silent, 16);
    assert!(live.stats().slowdown >= 0.0);
}

#[test]
fn an_engine_that_cannot_be_built_or_faults_is_reported() {
    let (_b, e) = ends();
    let live = LiveBackend::start(48_000, || Err::<Ramp, _>("no images".into()), e).unwrap();
    wait_for(|| live.state() == LiveState::Failed);
    let (_b, e) = ends();
    let live = LiveBackend::start(
        48_000,
        || {
            let mut r = Ramp::new(10);
            r.fail_at_limit = true;
            Ok(r)
        },
        e,
    )
    .unwrap();
    wait_for(|| live.state() == LiveState::Failed);
    let (_b, e) = ends();
    let live =
        LiveBackend::start(48_000, || -> Result<Ramp, String> { panic!("boom") }, e).unwrap();
    wait_for(|| live.state() == LiveState::Failed);
}

#[test]
fn ring_events_reach_the_engine() {
    let (mut bridge, e) = ends();
    let ramp = Ramp::new(0);
    let seen = std::sync::Arc::clone(&ramp.seen);
    let _live = LiveBackend::start(48_000, move || Ok(ramp), e).unwrap();
    let event = LleEvent::ProgramChange {
        channel: 0,
        program: 4,
    };
    assert!(bridge
        .tx
        .as_mut()
        .unwrap()
        .push(Stamped { offset: 9, event }));
    wait_for(|| seen.lock().unwrap().as_slice() == [event]);
}

/// The worker publishes `produced` after its pushes, so the callback can have consumed more.
#[test]
fn consuming_frames_before_they_are_published_does_not_underflow() {
    let (_tx, rx) = channel::<Frame>(8);
    let shared = Arc::new(Shared::default());
    shared.consumed.store(5, Ordering::Release);
    shared.produced.store(3, Ordering::Release);
    let mut live = LiveBackend {
        shared,
        audio: rx,
        rate: 48_000,
        playing: false,
        worker: None,
    };
    assert_eq!(read(&mut live, 4), vec![0.0; 4]);
    assert!(!live.playing);
}

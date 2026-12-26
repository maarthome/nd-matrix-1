//! The audio side of the live LLE backend: `render_audio` replaces the block without allocating.
//! Own test binary because of the counting `#[global_allocator]`; counting is armed per thread.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::time::{Duration, Instant};

use nord_core::lle_io::{LleEvent, LleInput, LleTelemetry, TelemetrySnapshot};
use nord_plugin::lle_bridge::live::{BlockEngine, LiveState, PREFILL_FRAMES};
use nord_plugin::lle_bridge::LleBridge;

thread_local! {
    static ARMED: Cell<bool> = const { Cell::new(false) };
    static COUNT: Cell<u64> = const { Cell::new(0) };
}

struct Counting;

fn count() {
    if ARMED.try_with(Cell::get).unwrap_or(false) {
        let _ = COUNT.try_with(|c| c.set(c.get() + 1));
    }
}

// SAFETY: every call goes to the system allocator unchanged; the counter only adds.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count();
        System.alloc(layout)
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        count();
        System.realloc(ptr, layout, size)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// Left 0.25, right 0.75, for ever.
struct Steady;

impl LleInput for Steady {
    fn handle_event(&mut self, _event: LleEvent) {}
}

impl LleTelemetry for Steady {
    fn fill_telemetry(&self, _out: &mut TelemetrySnapshot) {}
}

impl BlockEngine for Steady {
    fn render_block(&mut self, left: &mut [f32], right: &mut [f32]) -> usize {
        left.fill(0.25);
        right.fill(0.75);
        left.len()
    }

    fn fault(&self) -> Option<&str> {
        None
    }
}

#[test]
fn a_live_engine_replaces_the_block_without_allocating() {
    let mut bridge = LleBridge::active(16);
    assert!(bridge.start_live(48_000, || Ok(Steady)));
    let t = Instant::now();
    while bridge
        .live_stats()
        .is_none_or(|s| s.frames < PREFILL_FRAMES as u64)
    {
        assert!(t.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(1));
    }
    let (mut l, mut r, mut mono) = ([9.0f32; 256], [9.0f32; 256], [9.0f32; 256]);
    ARMED.with(|a| a.set(true));
    let stereo = bridge.render_audio(&mut [&mut l, &mut r]);
    let one = bridge.render_audio(&mut [&mut mono]);
    bridge.end_block();
    ARMED.with(|a| a.set(false));
    assert_eq!(COUNT.with(Cell::get), 0);
    assert!(stereo && one);
    assert_eq!((l, r, mono), ([0.25; 256], [0.75; 256], [0.5; 256]));
    assert_eq!(bridge.live_stats().unwrap().state, LiveState::Running);
}

#[test]
fn without_a_live_engine_the_block_is_untouched() {
    let (mut l, mut r) = ([9.0f32; 8], [9.0f32; 8]);
    for mut bridge in [LleBridge::off(), LleBridge::active(4)] {
        assert!(!bridge.render_audio(&mut [&mut l, &mut r]));
        assert!(bridge.live_stats().is_none());
    }
    assert!(!LleBridge::off().start_live(48_000, || Ok(Steady)));
    let mut failed = LleBridge::active(4);
    assert!(failed.start_live(48_000, || Err::<Steady, _>("no images".into())));
    let t = Instant::now();
    while failed.live_stats().unwrap().state != LiveState::Failed {
        assert!(t.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(!failed.render_audio(&mut [&mut l, &mut r]));
    assert_eq!((l, r), ([9.0; 8], [9.0; 8]));
}

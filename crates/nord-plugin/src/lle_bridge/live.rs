//! The live LLE backend: the engine runs on its own worker thread and the audio callback only
//! reads a ring of finished frames.
//!
//! The engine is far slower than real time (`docs/research/lle-live-backend.md`), so it can not
//! run in the callback. [`LiveBackend::read`] is wait free: atomics and the SPSC ring, no
//! allocation, no lock, no syscall. When the ring runs dry it gives silence until
//! [`PREFILL_FRAMES`] frames are ready again, and counts the silent frames. The worker takes the
//! host events between blocks, so their sample offsets are not kept.

use super::stamped::drain_stamped;
use super::StampedEnds;
use nord_core::lle_io::ring::{channel, Wire};
use nord_core::lle_io::telemetry::TelemetrySnapshot;
use nord_core::lle_io::{Consumer, LleEvent, LleInput, LleTelemetry, Pedal, Producer};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Frames the worker renders at a time.
///
/// ASSUMED design choice: events wait at most one block, 1.3 ms at 48 kHz of engine output.
pub const BLOCK_FRAMES: usize = 64;
/// Frames the ring holds (ASSUMED design choice, 85 ms at 48 kHz).
pub const RING_FRAMES: usize = 4096;
/// Frames that must be ready before playback starts or restarts (ASSUMED design choice: half
/// the ring, so an engine just under real time plays long stretches, not single blocks).
pub const PREFILL_FRAMES: usize = 2048;

/// An engine the worker can drive.
pub trait BlockEngine: LleInput + LleTelemetry {
    /// Fills the block at the host rate; returns how many frames are real (the rest is silence).
    fn render_block(&mut self, left: &mut [f32], right: &mut [f32]) -> usize;
    /// Why the engine stopped for good, if it did.
    fn fault(&self) -> Option<&str>;
}

/// The firmware acts on CC 64 only for the values 0, 64 and 127
/// (`docs/research/pedals-firmware.md` s3), so a continuous pedal depth is reduced to them.
///
/// ASSUMED: the two thresholds (32 and 96), the middle of each gap.
pub fn sustain_steps(event: LleEvent) -> LleEvent {
    let step = |v: u8| match v {
        0..=31 => 0,
        32..=95 => 64,
        _ => 127,
    };
    match event {
        LleEvent::ControlChange {
            channel,
            controller: 64,
            value,
        } => LleEvent::ControlChange {
            channel,
            controller: 64,
            value: step(value),
        },
        LleEvent::Pedal {
            channel,
            pedal: Pedal::Sustain,
            value,
        } => LleEvent::Pedal {
            channel,
            pedal: Pedal::Sustain,
            value: step(value),
        },
        other => other,
    }
}

/// One stereo frame in the audio ring.
#[derive(Clone, Copy)]
struct Frame(f32, f32);

impl Wire for Frame {
    fn to_wire(self) -> [u8; 16] {
        let mut b = [0; 16];
        b[..4].copy_from_slice(&self.0.to_le_bytes());
        b[4..8].copy_from_slice(&self.1.to_le_bytes());
        b
    }

    fn from_wire(b: [u8; 16]) -> Self {
        Self(
            f32::from_le_bytes([b[0], b[1], b[2], b[3]]),
            f32::from_le_bytes([b[4], b[5], b[6], b[7]]),
        )
    }
}

/// Where the worker stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveState {
    /// Building the engine (the ARM boot takes seconds).
    Starting,
    Running,
    /// The engine could not be built, faulted or panicked.
    Failed,
}

/// Counters for the status line and the measurement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiveStats {
    pub state: LiveState,
    pub frames: u64,
    /// Silent frames handed out while the engine was running.
    pub silent: u64,
    /// Render time over audio time: above 1 the engine is slower than real time.
    pub slowdown: f64,
}

#[derive(Default)]
struct Shared {
    stop: AtomicBool,
    state: AtomicU8,
    produced: AtomicU64,
    consumed: AtomicU64,
    silent: AtomicU64,
    busy_ns: AtomicU64,
}

impl Shared {
    fn state(&self) -> LiveState {
        match self.state.load(Ordering::Acquire) {
            0 => LiveState::Starting,
            1 => LiveState::Running,
            _ => LiveState::Failed,
        }
    }

    fn set(&self, s: LiveState) {
        self.state.store(s as u8, Ordering::Release);
    }
}

/// Marks the backend failed if the worker unwinds.
struct FailOnPanic(Arc<Shared>);

impl Drop for FailOnPanic {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.0.set(LiveState::Failed);
        }
    }
}

/// The audio side of a running worker. Dropping it stops and joins the worker, so drop it off
/// the audio thread (it can wait for the engine to finish booting).
pub struct LiveBackend {
    shared: Arc<Shared>,
    audio: Consumer<Frame>,
    rate: u32,
    playing: bool,
    worker: Option<JoinHandle<()>>,
}

impl LiveBackend {
    /// Starts the worker; `build` runs on it (the engine need not be `Send`).
    pub fn start<E: BlockEngine>(
        rate: u32,
        build: impl FnOnce() -> Result<E, String> + Send + 'static,
        ends: StampedEnds,
    ) -> Result<Self, String> {
        let shared = Arc::new(Shared::default());
        let (tx, rx) = channel::<Frame>(RING_FRAMES);
        let theirs = Arc::clone(&shared);
        let worker = std::thread::Builder::new()
            .name("lle-live".into())
            .spawn(move || {
                let _guard = FailOnPanic(Arc::clone(&theirs));
                match build() {
                    Ok(engine) => run(engine, &theirs, tx, ends),
                    Err(e) => {
                        nih_plug::nih_log!("LLE engine did not start: {e}");
                        theirs.set(LiveState::Failed);
                    }
                }
            })
            .map_err(|e| format!("LLE worker thread: {e}"))?;
        Ok(Self {
            shared,
            audio: rx,
            rate,
            playing: false,
            worker: Some(worker),
        })
    }

    pub fn state(&self) -> LiveState {
        self.shared.state()
    }

    pub fn stats(&self) -> LiveStats {
        let s = &*self.shared;
        let frames = s.produced.load(Ordering::Relaxed);
        let audio_ns = frames as f64 / f64::from(self.rate.max(1)) * 1e9;
        LiveStats {
            state: s.state(),
            frames,
            silent: s.silent.load(Ordering::Relaxed),
            slowdown: s.busy_ns.load(Ordering::Relaxed) as f64 / audio_ns.max(1.0),
        }
    }

    /// Calls `sink(index, left, right)` for `n` frames. Real-time safe.
    pub fn read(&mut self, n: usize, mut sink: impl FnMut(usize, f32, f32)) {
        let s = &*self.shared;
        let mut consumed = s.consumed.load(Ordering::Relaxed);
        if !self.playing {
            // saturating: popped frames may not be counted in `produced` yet
            let ready = s.produced.load(Ordering::Acquire).saturating_sub(consumed);
            self.playing = ready >= PREFILL_FRAMES as u64;
        }
        let mut silent = 0;
        for i in 0..n {
            let frame = if self.playing { self.audio.pop() } else { None };
            match frame {
                Some(f) => {
                    consumed += 1;
                    sink(i, f.0, f.1);
                }
                None => {
                    self.playing = false;
                    silent += 1;
                    sink(i, 0.0, 0.0);
                }
            }
        }
        s.consumed.store(consumed, Ordering::Release);
        if s.state() == LiveState::Running {
            s.silent.fetch_add(silent, Ordering::Relaxed);
        }
    }
}

impl Drop for LiveBackend {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Release);
        if let Some(w) = self.worker.take() {
            // a panic already set the state and printed itself
            let _ = w.join();
        }
    }
}

fn run<E: BlockEngine>(mut engine: E, s: &Shared, mut tx: Producer<Frame>, mut ends: StampedEnds) {
    let mut scratch = Box::<TelemetrySnapshot>::default();
    let (mut left, mut right) = ([0.0f32; BLOCK_FRAMES], [0.0f32; BLOCK_FRAMES]);
    let mut produced = 0u64;
    s.set(LiveState::Running);
    while !s.stop.load(Ordering::Acquire) {
        drain_stamped(&mut engine, &mut ends.events);
        let queued = produced - s.consumed.load(Ordering::Acquire);
        let mut made = 0;
        if queued + BLOCK_FRAMES as u64 <= RING_FRAMES as u64 {
            let t = Instant::now();
            made = engine.render_block(&mut left, &mut right);
            s.busy_ns
                .fetch_add(t.elapsed().as_nanos() as u64, Ordering::Relaxed);
            for (l, r) in left.iter().zip(&right).take(made) {
                // never full: `queued` is checked above and only this thread pushes
                tx.push(Frame(*l, *r));
            }
            produced += made as u64;
            s.produced.store(produced, Ordering::Release);
            engine.publish_telemetry(&mut scratch, &mut ends.telemetry);
        }
        if let Some(e) = engine.fault() {
            nih_plug::nih_log!("LLE engine stopped: {e}");
            s.set(LiveState::Failed);
            return;
        }
        if made == 0 {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}

#[cfg(test)]
pub(crate) mod support;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod pedal_tests {
    use super::*;

    #[test]
    fn a_continuous_sustain_depth_becomes_the_three_firmware_values() {
        let cc = |value| LleEvent::ControlChange {
            channel: 1,
            controller: 64,
            value,
        };
        for (v, want) in [(0, 0), (31, 0), (32, 64), (95, 64), (96, 127), (127, 127)] {
            assert_eq!(sustain_steps(cc(v)), cc(want), "{v}");
            let pedal = |value| LleEvent::Pedal {
                channel: 1,
                pedal: Pedal::Sustain,
                value,
            };
            assert_eq!(sustain_steps(pedal(v)), pedal(want), "{v}");
        }
        let other = LleEvent::ControlChange {
            channel: 1,
            controller: 11,
            value: 40,
        };
        assert_eq!(sustain_steps(other), other);
    }
}

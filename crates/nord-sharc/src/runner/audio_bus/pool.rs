//! Worker threads that run the passes of a wave ([`super::tick`]). A node moves into its job and
//! back, so no borrow crosses a thread; after the first wave the jobs, frame buffers and queues
//! are reused. Offline oracle only: the queues are behind a mutex.
use super::scratch::{self, Scratch};
use super::{BusNode, Frame};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

/// Takes the place of a node while a job holds it (zero sized: boxing it does not allocate).
struct Away;

impl BusNode for Away {
    fn in_frames(&self) -> usize {
        0
    }
    fn run_pass(&mut self, _: &[Frame]) -> Result<Vec<Frame>, String> {
        Err("internal: the node is on a worker".into())
    }
}

/// One pass to run.
struct Job {
    index: usize,
    node: Box<dyn BusNode>,
    input: Vec<Frame>,
    ports: Vec<(u32, Vec<Frame>)>,
    out: Vec<Frame>,
    error: Option<String>,
    ns: u64,
}

impl Job {
    fn run(&mut self) {
        let t0 = std::time::Instant::now();
        let ran = catch_unwind(AssertUnwindSafe(|| {
            scratch::with_slices(&self.ports, |slices| {
                self.node.run_pass_into(&self.input, slices, &mut self.out)
            })
        }));
        self.error = match ran {
            Ok(r) => r.err(),
            Err(p) => Some(format!(
                "panicked: {}",
                crate::runner::threaded_bus::panic_text(p.as_ref())
            )),
        };
        self.ns = t0.elapsed().as_nanos() as u64;
    }
}

#[derive(Default)]
struct Queues {
    /// Jobs not started; the last one is taken first.
    todo: Vec<Job>,
    done: Vec<Job>,
    stop: bool,
}

#[derive(Default)]
struct Shared {
    queues: Mutex<Queues>,
    work: Condvar,
    finished: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Queues> {
        // passes run outside the lock and their panics are caught, so the data is whole
        self.queues.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wait<'a>(&self, on: &Condvar, q: MutexGuard<'a, Queues>) -> MutexGuard<'a, Queues> {
        on.wait(q).unwrap_or_else(PoisonError::into_inner)
    }
}

fn work(shared: &Shared) {
    let mut q = shared.lock();
    loop {
        if let Some(mut job) = q.todo.pop() {
            drop(q);
            job.run();
            q = shared.lock();
            q.done.push(job);
            shared.finished.notify_one();
        } else if q.stop {
            return;
        } else {
            q = shared.wait(&shared.work, q);
        }
    }
}

pub(super) struct Pool {
    shared: Arc<Shared>,
    threads: Vec<JoinHandle<()>>,
}

impl Pool {
    pub fn new(workers: usize, nodes: usize) -> Self {
        Self::start(workers, nodes, |shared| {
            std::thread::spawn(move || work(&shared))
        })
    }

    /// [`Pool::new`] with the thread start of the caller. The pool exists before the first worker,
    /// so a `spawn` that panics drops it, which stops and joins the workers already running.
    fn start(
        workers: usize,
        nodes: usize,
        mut spawn: impl FnMut(Arc<Shared>) -> JoinHandle<()>,
    ) -> Self {
        let mut pool = Self {
            shared: Arc::default(),
            threads: Vec::with_capacity(workers),
        };
        {
            let mut q = pool.shared.lock();
            q.todo.reserve(nodes);
            q.done.reserve(nodes);
        }
        for _ in 0..workers {
            let thread = spawn(pool.shared.clone());
            pool.threads.push(thread);
        }
        pool
    }

    pub fn workers(&self) -> usize {
        self.threads.len()
    }

    /// Runs the passes of `wave` on the workers and the calling thread; returns the failing node
    /// of the lowest index.
    pub fn run(
        &mut self,
        nodes: &mut [Box<dyn BusNode>],
        s: &mut Scratch,
        wave: &[usize],
    ) -> Option<(usize, String)> {
        let shared = &*self.shared;
        {
            let mut q = shared.lock();
            for &i in wave {
                q.todo.push(Job {
                    index: i,
                    node: std::mem::replace(&mut nodes[i], Box::new(Away)),
                    input: std::mem::take(&mut s.input[i]),
                    ports: std::mem::take(&mut s.ports[i]),
                    out: std::mem::take(&mut s.out[i]),
                    error: None,
                    ns: 0,
                });
            }
            // the longest pass last, so it is taken first (timing only orders the work)
            q.todo.sort_unstable_by_key(|j| s.last_ns[j.index]);
        }
        shared.work.notify_all();
        let mut q = shared.lock();
        while let Some(mut job) = q.todo.pop() {
            drop(q);
            job.run();
            q = shared.lock();
            q.done.push(job);
        }
        while q.done.len() < wave.len() {
            q = shared.wait(&shared.finished, q);
        }
        let mut failed: Option<(usize, String)> = None;
        for job in q.done.drain(..) {
            let i = job.index;
            nodes[i] = job.node;
            s.input[i] = job.input;
            s.ports[i] = job.ports;
            s.out[i] = job.out;
            s.last_ns[i] = job.ns;
            if let Some(e) = job.error {
                if failed.as_ref().is_none_or(|f| i < f.0) {
                    failed = Some((i, e));
                }
            }
        }
        failed
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        self.shared.lock().stop = true;
        self.shared.work.notify_all();
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Adds its index to every input frame, fails or panics on request.
    struct Echo(u8);

    impl BusNode for Echo {
        fn in_frames(&self) -> usize {
            1
        }
        fn run_pass(&mut self, input: &[Frame]) -> Result<Vec<Frame>, String> {
            match self.0 {
                8 => Err("eight".into()),
                9 => panic!("nine"),
                k => Ok(vec![[input[0][0] + f32::from(k); 2]]),
            }
        }
    }

    fn run(kinds: &[u8]) -> (Option<(usize, String)>, Vec<Vec<Frame>>) {
        let mut nodes: Vec<Box<dyn BusNode>> = kinds
            .iter()
            .map(|&k| Box::new(Echo(k)) as Box<dyn BusNode>)
            .collect();
        let mut s = Scratch::new(nodes.len());
        s.input.iter_mut().for_each(|i| i.push([10.0; 2]));
        let wave: Vec<usize> = (0..nodes.len()).collect();
        let mut pool = Pool::new(2, nodes.len());
        assert_eq!(pool.workers(), 2);
        let failed = pool.run(&mut nodes, &mut s, &wave);
        // the nodes are back, not the stand-in
        assert!(nodes.iter().all(|n| n.in_frames() == 1));
        (failed, s.out)
    }

    #[test]
    fn every_pass_runs_once_and_returns_its_frames_to_its_slot() {
        let (failed, out) = run(&[1, 2, 3, 4, 5]);
        assert_eq!(failed, None);
        let got: Vec<f32> = out.iter().map(|o| o[0][0]).collect();
        assert_eq!(got, [11.0, 12.0, 13.0, 14.0, 15.0]);
    }

    #[test]
    fn the_lowest_failing_node_is_reported_and_a_panic_does_not_hang() {
        assert_eq!(run(&[1, 9, 8]).0, Some((1, "panicked: nine".into())));
        assert_eq!(run(&[1, 8, 9]).0, Some((1, "eight".into())));
    }

    #[test]
    fn a_failed_start_stops_and_joins_the_workers_already_running() {
        let mut shared = std::sync::Weak::new();
        let mut started = 0;
        let failed = catch_unwind(AssertUnwindSafe(|| {
            Pool::start(3, 1, |s| {
                assert!(started < 2, "no third thread");
                started += 1;
                shared = Arc::downgrade(&s);
                std::thread::spawn(move || work(&s))
            })
        }));
        assert!(failed.is_err());
        assert_eq!(started, 2);
        // every worker holds the queues until it returns, so none is left
        assert_eq!(shared.strong_count(), 0);
    }

    #[test]
    fn the_stand_in_refuses_to_run() {
        assert_eq!(Away.in_frames(), 0);
        assert!(Away.run_pass(&[]).is_err());
    }
}

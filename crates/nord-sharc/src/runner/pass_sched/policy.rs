//! What each thread of a pass-scheduler run does at its start: with `NS4_RT_SCHED=1` it takes the
//! real-time scheduling policy of [`rt_sched`](crate::runner::rt_sched) for the length of the run.
use crate::runner::rt_sched::{
    apply_if_enabled, default_backend, rt_sched_enabled, DefaultBackend, PinMode, RtGuard,
    RtPolicy, ThreadRole,
};

/// The thread-start hook of a run over `cores` core threads plus the coordinator. The policy is
/// planned here, once, before the threads exist: applying it allocates and makes system calls, so
/// it happens at thread start and never in the pass loop. The guard the hook returns reverts the
/// policy when dropped; `None` when the policy is off or was refused (printed, the run goes on).
pub(super) fn thread_policy(
    cores: usize,
) -> impl Fn(ThreadRole) -> Option<RtGuard<DefaultBackend>> + Send + Sync + 'static {
    let policy = rt_sched_enabled().then(|| {
        // SMT is not detected (`windows-rt-scheduling.md` s3), so siblings are not avoided
        RtPolicy::audio_for(&default_backend(), cores, true, false, PinMode::Hard)
    });
    move |role| {
        policy
            .as_ref()
            .and_then(|p| match apply_if_enabled(p, role) {
                Ok(guard) => {
                    if let Some(g) = guard.as_ref().filter(|g| !g.applied().ok()) {
                        eprintln!("rt_sched {role:?}: {:?}", g.applied());
                    }
                    guard
                }
                Err(e) => {
                    eprintln!("rt_sched {role:?}: {e}");
                    None
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::super::sched::{run_ticks, run_ticks_hooked};
    use super::super::support::poll_job;
    use super::super::{Engine, PassJob};
    use super::*;
    use std::sync::{Arc, Mutex};

    struct Held(Arc<Mutex<Vec<String>>>, ThreadRole);
    impl Drop for Held {
        fn drop(&mut self) {
            self.0.lock().unwrap().push(format!("drop {:?}", self.1));
        }
    }

    fn three_jobs() -> Vec<PassJob> {
        ["a", "b", "c"]
            .map(|n| poll_job(n, Engine::Interp))
            .into_iter()
            .collect()
    }

    #[test]
    fn every_thread_takes_the_hook_once_and_releases_it_with_the_same_results() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let seen = log.clone();
        let hooked = run_ticks_hooked(
            three_jobs(),
            1,
            3,
            |job, _| job.run_pass(),
            move |role| {
                seen.lock().unwrap().push(format!("take {role:?}"));
                Held(seen.clone(), role)
            },
        )
        .unwrap();
        let mut got = log.lock().unwrap().clone();
        got.sort();
        let roles = ["Coordinator", "Core(0)", "Core(1)", "Core(2)"];
        let want: Vec<String> = ["drop", "take"]
            .iter()
            .flat_map(|a| roles.iter().map(move |r| format!("{a} {r}")))
            .collect();
        assert_eq!(got, want);
        let plain = run_ticks(three_jobs(), 1, 3).unwrap();
        for (a, b) in plain.jobs.iter().zip(&hooked.jobs) {
            assert!(a.core.state_mismatch(&b.core).is_none(), "{}", a.name);
        }
    }
}

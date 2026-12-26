//! ARM0 contenders of `lle-gates`: the six-phase tick loop of `arm-lle-bench`
//! (`arm_bench::run_all_with`, per-tick wall time) on one booted machine, cloned for every run.
//! Every tier runs the same loop with idle skipping: `plain` and `predecode` through
//! `Machine::run_tick_idle`, `sb` through `nord_lle::arm_tier::tick`, the tick the LLE engine runs
//! on the superblock tier. `sb-native` is listed as unavailable instead of being measured as
//! something else.

use crate::exact::pair_fingerprint;
use crate::sched::{Contender, RunError, Sample};
use nord_arm::machine::Machine;
use nord_lle::arm_tier;
use nord_lle::tiers::ArmTier;
use nord_tools::arm_bench::{run_all, run_all_with, Run};
use std::cell::OnceCell;
use std::rc::Rc;

/// A tier as the command line names it and what it needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// `Cpu::step`, the oracle path (`Machine::predecode = false`), with idle skipping.
    Plain,
    /// The predecode cache (the default of `Machine::new`), with idle skipping: the loop of
    /// `arm-lle-bench`, and tier 1 of the A/B with `Sb`.
    Predecode,
    /// Superblock tier 2 with idle skipping (`nord_lle::arm_tier`), traces built during the run.
    Sb,
    /// Superblock tier 3, native code (`sb-native`).
    SbNative,
}

pub const TIERS: [(&str, Tier); 4] = [
    ("plain", Tier::Plain),
    ("predecode", Tier::Predecode),
    ("sb", Tier::Sb),
    ("sb-native", Tier::SbNative),
];

/// Why a tier cannot be measured here, `None` when it can.
pub fn unavailable(tier: Tier) -> Option<&'static str> {
    match tier {
        Tier::SbNative => Some(
            "the native backend is a skeleton (NativeBackend::compile returns None), so it would measure tier 2",
        ),
        _ => None,
    }
}

/// Which ticks of a budget the tier 2 run builds no trace in. The guest run is deterministic, so
/// the answer is the same for every run; it is found once, by an extra untimed run.
pub type BuildFree = Rc<OnceCell<Vec<bool>>>;

/// The run of one tier: all phases at `budget` instructions per tick, ticks in microseconds.
/// `predecode` and `sb` also report the ticks of `free`, so their ratio is over the same work.
pub fn run_tier(
    base: &Machine,
    tier: Tier,
    budget: u64,
    scale: usize,
    free: &BuildFree,
) -> Result<Sample, RunError> {
    if let Some(why) = unavailable(tier) {
        return Err(RunError::Unavailable(why.into()));
    }
    let free = (tier != Tier::Plain).then(|| free.get_or_init(|| run_sb(base, budget, scale).1));
    let r = if tier == Tier::Sb {
        run_sb(base, budget, scale).0
    } else {
        let mut m = base.clone();
        m.predecode = tier == Tier::Predecode;
        run_all(&m, budget, scale)
    };
    Ok(sample(r, free.map(Vec::as_slice)))
}

/// The loop on tier 2 from a cold `SbState`, and the ticks in which it built no trace.
fn run_sb(base: &Machine, budget: u64, scale: usize) -> (Run, Vec<bool>) {
    let (mut sb, _) = arm_tier::new_state(ArmTier::Superblock);
    let mut free = Vec::new();
    let r = run_all_with(base, budget, scale, |m, insns, idle| {
        let built = sb.stats.built;
        let stop = arm_tier::tick(m, &mut sb, insns, idle);
        free.push(sb.stats.built == built);
        stop
    });
    (r, free)
}

fn sample(r: Run, free: Option<&[bool]>) -> Sample {
    let us: Vec<f64> = r.ms.iter().map(|ms| ms * 1e3).collect();
    let steady_us = free.map(|f| {
        us.iter()
            .zip(f)
            .filter(|(_, free)| **free)
            .map(|(us, _)| *us)
            .collect()
    });
    Sample {
        us,
        // thread cycles are not microseconds on every platform: no CPU column for the ARM loop
        cpu_us: Vec::new(),
        steps: Vec::new(),
        counters: None,
        steady: true,
        fingerprint: Some(pair_fingerprint(r.state, r.digest)),
        steady_us,
    }
}

pub fn contender(
    base: Rc<Machine>,
    name: &str,
    tier: Tier,
    budget: u64,
    scale: usize,
    free: BuildFree,
) -> Contender {
    Contender {
        label: name.into(),
        timed: true,
        run: Box::new(move || run_tier(&base, tier, budget, scale, &free)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_native_tier_says_why_it_is_not_measured() {
        for t in [Tier::Plain, Tier::Predecode, Tier::Sb] {
            assert!(unavailable(t).is_none(), "{t:?}");
        }
        assert!(unavailable(Tier::SbNative).unwrap().contains("skeleton"));
        let m = Machine::new();
        assert!(
            matches!(run_tier(&m, Tier::SbNative, 1000, 1, &BuildFree::default()), Err(RunError::Unavailable(w)) if w.contains("native"))
        );
    }

    /// A machine that counts in a loop: `add r0,r0,#1 ; b .-4`.
    fn counter() -> Machine {
        let mut m = Machine::new();
        m.bus.mem.write32(0xC000_0000, 0xE280_0001);
        m.bus.mem.write32(0xC000_0004, 0xEAFF_FFFD);
        m.cpu.r[15] = 0xC000_0000;
        m
    }

    #[test]
    fn sb_ends_where_predecode_ends_and_both_report_the_same_build_free_ticks() {
        let (m, free) = (counter(), BuildFree::default());
        let a = run_tier(&m, Tier::Predecode, 3_000, 1, &free).unwrap();
        let b = run_tier(&m, Tier::Sb, 3_000, 1, &free).unwrap();
        assert_eq!(a.fingerprint, b.fingerprint, "state and messages agree");
        assert!(a.fingerprint.is_some());
        assert_eq!(a.us.len(), b.us.len());
        let n = free.get().unwrap().iter().filter(|f| **f).count();
        assert!(n > 0 && n < a.us.len(), "the tick that builds is left out");
        assert_eq!(a.steady_us.unwrap().len(), n);
        assert_eq!(b.steady_us.unwrap().len(), n);
        let p = run_tier(&m, Tier::Plain, 3_000, 1, &free).unwrap();
        assert!(p.steady_us.is_none());
    }

    #[test]
    fn tier_names_are_unique() {
        let mut n: Vec<&str> = TIERS.iter().map(|t| t.0).collect();
        n.sort_unstable();
        n.dedup();
        assert_eq!(n.len(), TIERS.len());
    }
}

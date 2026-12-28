//! The synth cabinet switch of the shared firmware options (`FirmwareFx::synth_cab`, on by
//! default, `--legacy-synth-cab` turns it off).
//!
//! The synth units' cabinet words are read from the OS update file `NS4_WAVE_TABLES` names (D128),
//! so `--fx-synth-cab` is refused where no readable file is named, instead of reporting a cabinet
//! that is not running. A switch set without the flag (the default, a host's options) cannot be
//! refused:
//! the synth layers then keep the organ and piano cabinet, which
//! [`Stage4Engine::synth_cab_missing`] reports. The setup paths also say so once on stderr when a
//! file is named and cannot be used (no file is the normal case and prints nothing);
//! `apply_exact` does not (it may run on the audio thread), so a host that moves the switch that
//! way must read the query.

use crate::engine::Stage4Engine;
use crate::fx::{fw_synth_cab, DelayUnit, LayerFxChain};

/// The flag.
pub(crate) const FLAG: &str = "--fx-synth-cab";

/// Checks that the flag can be honoured with `NS4_WAVE_TABLES = env`. Setup time only.
pub(crate) fn check(env: Option<&str>) -> Result<(), String> {
    match fw_synth_cab::load(env) {
        Ok(Some(_)) => Ok(()),
        Ok(None) => Err(format!("{FLAG} needs NS4_WAVE_TABLES (an OS update file)")),
        Err(why) => Err(format!("{FLAG}: {why}")),
    }
}

/// What a switch with no cabinet prints.
fn fallback_notice(env: Option<&str>) -> String {
    let why = match check(env) {
        Err(why) => why,
        Ok(()) => format!("{FLAG}: the cabinets were not attached"),
    };
    format!("warning: {why}; the synth layers keep the organ and piano amp cabinet")
}

/// Whether a missing cabinet is worth a warning: only when an update file is named. Without one
/// the default switch has nothing to run, which is not a fault.
fn worth_a_warning(env: Option<&str>) -> bool {
    env.is_some_and(|v| !v.trim().is_empty())
}

/// Prints [`fallback_notice`] once per process. Setup time only.
fn warn(env: Option<&str>) {
    if !worth_a_warning(env) {
        return;
    }
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| eprintln!("{}", fallback_notice(env)));
}

/// With the switch on, hands the cabinets to the synth chains ([`attach`]).
pub(crate) fn apply(engine: &mut Stage4Engine, on: bool, env: Option<&str>) {
    if on {
        attach(engine, env);
        if synth_chains(engine).any(|c| !c.has_synth_cabs()) {
            warn(env);
        }
    }
}

fn synth_chains(engine: &Stage4Engine) -> impl Iterator<Item = &LayerFxChain> {
    let chains = engine.fx_chains.iter();
    chains.filter(|c| c.delay_unit == DelayUnit::Synth)
}

/// Reads the cabinets (once per file) and hands them to the three synth chains, where they wait for
/// the switch: a real-time host moves it with `apply_exact` on the audio thread, which reads no file,
/// so `Stage4Engine::reserve_audio_stages` calls this while the engine is built. Setup time only;
/// without a usable file the chains keep the organ and piano cabinet, with a warning if their
/// switch is already on.
pub(crate) fn attach(engine: &mut Stage4Engine, env: Option<&str>) {
    let Ok(Some(cabs)) = fw_synth_cab::load(env) else {
        if engine.synth_cab_missing() {
            warn(env);
        }
        return;
    };
    for c in engine.fx_chains.iter_mut() {
        if c.delay_unit == DelayUnit::Synth {
            c.set_synth_cabs(cabs);
        }
    }
}

impl Stage4Engine {
    /// Whether a synth layer chain has `FirmwareFx::synth_cab` on and no cabinet to run, so it
    /// plays the organ and piano one. A host shows this beside the switch. Allocation free.
    pub fn synth_cab_missing(&self) -> bool {
        synth_chains(self).any(|c| c.firmware_fx.synth_cab && !c.has_synth_cabs())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render_opts::FirmwareOptions;

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn the_switch_is_on_by_default_and_the_flag_needs_a_usable_update_file() {
        assert!(FirmwareOptions::default().fx.synth_cab);
        assert!(FirmwareOptions::firmware_all().fx.synth_cab);
        assert!(!FirmwareOptions::legacy_all().fx.synth_cab);
        // the default and the opt-out parse without any update file
        let opts = |a: &[&str]| FirmwareOptions::from_args_with_env(&args(a), None).unwrap();
        assert!(opts(&[]).fx.synth_cab);
        let off = opts(&["--legacy-synth-cab"]);
        assert!(!off.fx.synth_cab && off.summary().contains("legacy-synth-cab"));
        assert!(!opts(&["--legacy-fx-ports"]).fx.synth_cab);
        assert!(!worth_a_warning(None) && !worth_a_warning(Some("  ")));
        assert!(worth_a_warning(Some("no/such.exe")));
        let none = FirmwareOptions::from_args_with_env(&args(&[FLAG]), None).unwrap_err();
        assert!(none.contains("NS4_WAVE_TABLES"), "{none}");
        // an unreadable file is an error: from the parser (another loader may report it first) and,
        // from this switch, with its name
        let bad = Some("no/such/update.exe");
        assert!(FirmwareOptions::from_args_with_env(&args(&[FLAG]), bad).is_err());
        assert!(check(bad).unwrap_err().starts_with(FLAG));
    }

    #[test]
    fn a_switch_without_a_cabinet_is_reported() {
        let mut e = Stage4Engine::new(48_000.0);
        for c in e.fx_chains.iter_mut() {
            c.firmware_fx.synth_cab = false;
        }
        assert!(!e.synth_cab_missing(), "off");
        // the organ and piano chains never count
        e.fx_chains[0].firmware_fx.synth_cab = true;
        assert!(!e.synth_cab_missing());
        e.fx_chains[4].firmware_fx.synth_cab = true;
        attach(&mut e, None);
        assert!(e.synth_cab_missing());
        let cabs = crate::fx::fw_synth_cab::tests::synthetic_cabs();
        e.fx_chains[4].set_synth_cabs(cabs);
        assert!(!e.synth_cab_missing());
        let text = fallback_notice(None);
        assert!(
            text.contains("NS4_WAVE_TABLES") && text.contains("organ and piano"),
            "{text}"
        );
        assert!(fallback_notice(Some("no/such.exe")).contains("no/such"));
    }

    #[test]
    fn applying_without_a_file_leaves_the_engine_as_it_was() {
        let render = |on: bool| {
            let mut e = Stage4Engine::new(48_000.0);
            apply(&mut e, on, None);
            e.synth_a.note_on(60, 100);
            (0..2048).map(|_| e.render_frame()).collect::<Vec<_>>()
        };
        assert_eq!(render(false), render(true));
    }

    /// The standalone and the plugin build the engine, then move the switch with `apply_exact`.
    /// Needs the user's OS update file.
    #[test]
    fn a_reserved_engine_takes_the_switch_from_apply_exact() {
        if std::env::var("NS4_WAVE_TABLES").is_err() {
            nord_testskip::skip("needs the OS update file (NS4_WAVE_TABLES)");
            return;
        }
        let mut e = Stage4Engine::new(48_000.0);
        e.reserve_audio_stages();
        let mut o = FirmwareOptions::default();
        o.fx.synth_cab = false;
        o.apply_exact(&mut e);
        assert!(e.fx_chains.iter().all(|c| c.synth_cab_taps(1).is_none()));
        o.fx.synth_cab = true;
        o.apply_exact(&mut e);
        for (i, c) in e.fx_chains.iter().enumerate() {
            assert_eq!(c.synth_cab_taps(1).is_some(), i >= 4, "chain {i}");
        }
    }

    /// `ns4 bench --gui` builds its own engine. Needs the user's OS update file.
    #[test]
    fn the_gui_bench_engine_runs_the_cabinet_it_names() {
        if std::env::var("NS4_WAVE_TABLES").is_err() {
            nord_testskip::skip("needs the OS update file (NS4_WAVE_TABLES)");
            return;
        }
        let mut cfg = crate::bench_gui::GuiBenchConfig::default();
        cfg.options.fx.synth_cab = true;
        let e = crate::bench_gui::engine(&cfg);
        for (i, c) in e.fx_chains.iter().enumerate() {
            assert_eq!(c.synth_cab_taps(1).is_some(), i >= 4, "chain {i}");
        }
    }

    /// Needs the user's OS update file, like the other file-gated tests here.
    #[test]
    fn with_an_update_file_the_flag_parses_describes_and_reaches_the_synth_chains() {
        let Ok(path) = std::env::var("NS4_WAVE_TABLES") else {
            nord_testskip::skip("needs the OS update file (NS4_WAVE_TABLES)");
            return;
        };
        let o = FirmwareOptions::from_args_with_env(&args(&[FLAG]), Some(&path)).unwrap();
        assert!(o.fx.synth_cab);
        let mut e = Stage4Engine::new(48_000.0);
        apply(&mut e, true, Some(&path));
        for (i, c) in e.fx_chains.iter_mut().enumerate() {
            c.firmware_fx.synth_cab = true;
            assert_eq!(c.synth_cab_taps(1).is_some(), i >= 4, "chain {i}");
        }
    }
}

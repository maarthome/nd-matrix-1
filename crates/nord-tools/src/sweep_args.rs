//! Command line check of `program_sweep`: a flag that nothing reads is an error, not a silent
//! default render. A sweep with a typo, or with a switch this tool does not wire, used to print
//! the default numbers under the name of the switch.
//!
//! Switches are not listed here: one is known when applying it changes one of the baseline option
//! sets, so a switch added to the flag appliers is accepted without a second edit.

use nord_core::render_opts::FirmwareOptions;

/// Flags of `program_sweep` that take an unsigned integer (`--notes`: a comma separated list).
const NUMBER_FLAGS: [&str; 9] = [
    "--frames",
    "--limit",
    "--every",
    "--skip",
    "--velocity",
    "--wheel",
    "--aftertouch",
    "--pedal",
    "--notes",
];

/// Checks `args` (everything after the backup path). `apply` is the tool's switch applier; `extra`
/// lists the switches that act outside it.
pub fn check_args(
    args: &[String],
    apply: impl Fn(&mut FirmwareOptions, &[String]),
    extra: &[&str],
) -> Result<(), String> {
    let baselines = [
        FirmwareOptions::default(),
        FirmwareOptions::firmware_all(),
        FirmwareOptions::legacy_all(),
    ];
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        let name = arg.as_str();
        if name == "--only" || NUMBER_FLAGS.contains(&name) {
            let value = rest
                .next()
                .filter(|v| !v.starts_with("--"))
                .ok_or_else(|| format!("{name} needs a value"))?;
            // `--notes` is a comma separated list, the other number flags a single number.
            let numeric = |v: &str| v.trim().parse::<usize>().is_ok();
            let valid = match name {
                "--only" => true,
                "--notes" => value.split(',').all(numeric),
                _ => numeric(value),
            };
            if !valid {
                return Err(format!("{name}: invalid value {value:?}"));
            }
            continue;
        }
        let one = std::slice::from_ref(arg);
        let applied = |base: &FirmwareOptions, flags: &[String]| {
            let mut o = *base;
            apply(&mut o, flags);
            o
        };
        // The opt-out of a switch that is still opt-in changes no baseline: turn it on first.
        let opt_in = name
            .strip_prefix("--legacy-")
            .map(|x| applied(&baselines[0], &[format!("--{x}")]));
        let known = extra.contains(&name)
            || baselines
                .iter()
                .chain(&opt_in)
                .any(|base| applied(base, one) != *base);
        if !known {
            return Err(format!("unknown argument {name:?}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sweep_flags::apply_legacy_flags;

    fn check(a: &[&str]) -> Result<(), String> {
        let a: Vec<String> = a.iter().map(|s| (*s).to_string()).collect();
        check_args(&a, apply_legacy_flags, &["--legacy-1khz-tick"])
    }

    #[test]
    fn known_flags_and_values_pass() {
        check(&[]).unwrap();
        check(&[
            "--frames",
            "24000",
            "--limit",
            "8",
            "--every",
            "48",
            "--skip",
            "0",
            "--only",
            "Pad",
            "--notes",
            "60,64,67",
            "--velocity",
            "100",
            "--wheel",
            "127",
            "--aftertouch",
            "0",
            "--pedal",
            "64",
            "--legacy-1khz-tick",
            "--no-arp-gate",
        ])
        .unwrap();
    }

    #[test]
    fn unknown_or_malformed_arguments_are_named() {
        for bad in ["--fx-reverb-ring-word", "--frame", "stray"] {
            let err = check(&["--legacy-morph", bad]).unwrap_err();
            assert!(err.contains(bad), "{err}");
        }
        assert!(check(&["--frames"]).unwrap_err().contains("--frames"));
        assert!(check(&["--only", "--legacy-morph"]).is_err());
        assert!(check(&["--frames", "2s"]).is_err());
        assert!(check(&["--notes", "60,x"]).is_err());
    }

    #[test]
    fn every_flag_the_applier_reads_is_accepted() {
        let source = include_str!("sweep_flags.rs");
        let code = source.split("#[cfg(test)]").next().unwrap();
        let flags: Vec<&str> = code
            .split("has(\"")
            .skip(1)
            .filter_map(|s| s.split('"').next())
            .collect();
        assert!(flags.len() > 40, "{}", flags.len());
        for flag in flags {
            check(&[flag]).unwrap_or_else(|e| panic!("{e}"));
        }
    }
}

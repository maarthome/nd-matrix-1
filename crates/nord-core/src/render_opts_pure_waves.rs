//! The `synth_pure_waves` switch of the shared firmware options (on by default, D_FLIP).

#[cfg(test)]
mod tests {
    use crate::engine::Stage4Engine;
    use crate::render_opts::FirmwareOptions;

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn on_by_default_off_with_the_legacy_flags_and_applied_to_every_layer() {
        assert!(FirmwareOptions::default().synth_pure_waves);
        assert!(FirmwareOptions::firmware_all().synth_pure_waves);
        assert!(!FirmwareOptions::legacy_all().synth_pure_waves);
        let all = FirmwareOptions::from_args(&args(&["--legacy-all"])).unwrap();
        assert!(!all.synth_pure_waves);
        let off = FirmwareOptions::from_args(&args(&["--legacy-synth-pure-waves"])).unwrap();
        assert!(!off.synth_pure_waves && off.summary().contains("legacy-pure-waves"));
        let on = FirmwareOptions::from_args(&args(&["--synth-pure-waves"])).unwrap();
        assert!(on.synth_pure_waves && !on.summary().contains("legacy-pure-waves"));
        for (o, want) in [(on, true), (off, false)] {
            let mut e = Stage4Engine::new(48_000.0);
            o.apply_to(&mut e);
            for l in [&e.synth_a, &e.synth_b, &e.synth_c] {
                assert_eq!(l.fw_pure_waves, want);
            }
        }
    }
}

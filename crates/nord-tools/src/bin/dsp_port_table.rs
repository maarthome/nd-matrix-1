//! `dsp_port_table DIR`: the SPORT, DMA, DAI and SEC set-up of every DSP core as a Markdown table
//! (bean `ns4-lla4`, `docs/research/dsp-port-topology.md`).
//!
//! `DIR` is an image directory of `nord_lle::load` with `coreN_l2.bin` next to the SRAM images of
//! FX, PNO and ORG (`tools/ns4_dsp_ldr.py IMG --sram DIR/<chip>`). Every core is booted under its
//! preset with the register census on; the registers it writes and the DMA rings those registers
//! point at are printed. Nothing firmware-derived is stored in the source (D20, D128): the values
//! come from the user's own images at run time.

use nord_sharc::core::Core;
use nord_sharc::runner::live_presets::{boot_core, preset_named};
use nord_sharc::runner::periph_run::PeriphOpts;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

#[path = "dsp_port_table/sc57x.rs"]
mod sc57x;
#[path = "dsp_port_table/sharc2148x.rs"]
mod sharc2148x;

/// Last value written to every register of one boot.
type Regs = BTreeMap<u32, u32>;

/// `(chip, image stem, preset)` of every DSP core.
const CORES: [(&str, &str, &str); 8] = [
    ("FX", "core1", "fx1"),
    ("FX", "core2", "fx2"),
    ("PNO", "core1", "pno"),
    ("PNO", "core2", "org"),
    ("ORG", "core1", "org1"),
    ("ORG", "core2", "org"),
    ("SY", "core1", "sy"),
    ("SMP", "core1", "smp"),
];

/// `SPORT0A` .. `SPORT3B` of channel `n` (0..8).
fn half_name(n: u32) -> String {
    format!(
        "SPORT{}{}",
        n / 2,
        if n.is_multiple_of(2) { 'A' } else { 'B' }
    )
}

fn boot(data: &[u8], preset: &str) -> Result<(Core, Regs), String> {
    let p = preset_named(preset).ok_or_else(|| format!("no preset {preset}"))?;
    let periph = PeriphOpts {
        epdma: !p.sy,
        census: true,
        ..PeriphOpts::default()
    };
    let mut core = boot_core(data, &p, &periph)?;
    let regs = core
        .access_log()
        .ok_or("no census")?
        .entries()
        .filter_map(|(a, x)| x.last_write.map(|v| (a, v)))
        .collect();
    Ok((core, regs))
}

fn run(dir: &Path) -> Result<String, String> {
    let mut out = String::new();
    for (chip, stem, preset) in CORES {
        let read = |name: String| {
            let p = dir.join(chip).join(name);
            std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))
        };
        let (mut core, regs) = boot(&read(format!("{stem}_sram.bin"))?, preset)?;
        out += &format!("\n## {chip} {stem}\n\n");
        let sy = preset == "sy" || preset == "smp";
        out += &if sy {
            sharc2148x::report(&regs, &mut |a| core.dm_read(a).unwrap_or(0))
        } else {
            // the descriptors of both cores of a chip lie in the L2 image core 1 loads
            sc57x::report(&regs, &read("core1_l2.bin".into())?)
        };
    }
    Ok(out)
}

fn main() -> ExitCode {
    let Some(dir) = std::env::args().nth(1) else {
        eprintln!("usage: dsp_port_table DIR");
        return ExitCode::from(2);
    };
    match run(Path::new(&dir)) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("dsp_port_table: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels_are_named_as_dma0_to_dma7() {
        assert_eq!(
            [half_name(0), half_name(1), half_name(7)],
            ["SPORT0A", "SPORT0B", "SPORT3B"]
        );
    }

    #[test]
    fn every_core_has_a_preset_and_a_missing_image_is_reported() {
        assert!(CORES.iter().all(|c| preset_named(c.2).is_some()));
        let e = run(Path::new("/no/such/dir")).unwrap_err();
        assert!(e.contains("core1_sram.bin"), "{e}");
    }
}

//! `ReverbMulti::set_ring_words` against the oracle run on the same pointer words
//! (`python tools/fx_rvbmulti.py golden <core2_sram.bin> --line-words`, 3,600 and 30,000 calls).

use super::fw_ext40::E40;
use super::tests_fw_rvbm_golden::{fnv, run_ring};
use super::tests_fw_rvbm_golden_data::Golden;

const SHORT: &str = include_str!("../../../../docs/research/data/fx-rvbmulti-golden-ring.csv");
const LONG: &str = include_str!("../../../../docs/research/data/fx-rvbmulti-golden-ring-long.csv");

fn check(csv: &str) {
    let mut n = 0;
    for line in csv.lines().skip(1).filter(|l| !l.trim().is_empty()) {
        let f: Vec<&str> = line.trim().split(',').collect();
        let g = Golden {
            rvb_type: f[0].parse().unwrap(),
            noise: f[1] == "noise",
            amount: f[2].parse().unwrap(),
            calls: f[3].parse().unwrap(),
            hash: u64::from_str_radix(&f[4][2..], 16).unwrap(),
            nonzero: f[5].parse().unwrap(),
            first: f[6].parse().unwrap(),
        };
        let out = run_ring::<E40>(&g, g.calls);
        let flat = || out.iter().flatten().copied();
        let tag = format!("type {} noise {} calls {}", g.rvb_type, g.noise, g.calls);
        assert_eq!(
            flat().filter(|w| w & 0x7FFF_FFFF != 0).count(),
            g.nonzero,
            "{tag}"
        );
        assert_eq!(fnv(flat()), g.hash, "{tag}: hash of every output word");
        n += 1;
    }
    assert_eq!(n, 20);
}

#[test]
fn the_port_with_the_firmware_words_reproduces_the_oracle() {
    check(SHORT);
}

#[test]
fn the_port_with_the_firmware_words_equals_the_oracle_over_the_tail() {
    check(LONG);
}

//! How much the engine delay depends on the scale of its samples against the FX bus
//! (`docs/research/fx-delay-bus-and-colour.md`). Only the level stage's floor (0.01) and cap (1)
//! and the Analog shaper see the absolute level; everything else is linear.

use super::{DelayFilterMode, LayerFxChain};

const FILTERS: [DelayFilterMode; 4] = [
    DelayFilterMode::Off,
    DelayFilterMode::Lp,
    DelayFilterMode::Hp,
    DelayFilterMode::Bp,
];

/// Wet and dry output for a burst of level `amp` at the engine's scale, with the chain running it
/// `k` times louder and the result scaled back.
fn render(filter: DelayFilterMode, analog: bool, amp: f32, k: f32) -> Vec<f32> {
    let mut c = LayerFxChain::new(48_000.0);
    c.firmware_fx.delay_line = true;
    c.firmware_fx.delay_fb_filter = true;
    c.firmware_fx.delay_analog_fw = true;
    c.delay_enabled = true;
    c.delay_analog = analog;
    c.delay_filter = filter;
    c.delay_feedback = 0.8;
    c.delay_mix = 0.5;
    c.delay_time_ms = 20.0;
    c.snap_delay_time(120.0);
    let mut seed = 7_u32;
    (0..12_000)
        .map(|n| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let x = if n < 600 {
                amp * ((seed >> 8) as f32 / (1u32 << 23) as f32 - 1.0)
            } else {
                0.0
            };
            c.process_delay(x * k, x * k, 120.0, 1.0 / 48_000.0)[0] / k
        })
        .collect()
}

/// Level of the difference from the run at the engine's own scale, in dB.
fn departure_db(filter: DelayFilterMode, analog: bool, amp: f32, k: f32) -> f64 {
    let (a, b) = (
        render(filter, analog, amp, 1.0),
        render(filter, analog, amp, k),
    );
    let power = |v: &mut dyn Iterator<Item = f32>| v.map(|x| f64::from(x).powi(2)).sum::<f64>();
    let diff = power(&mut a[1000..].iter().zip(&b[1000..]).map(|(x, y)| x - y));
    10.0 * (diff / power(&mut a[1000..].iter().copied())).log10()
}

/// Two **illustrative** bus over engine values a factor of 20 apart (2.68 = `1 / 0.3732`, 0.135
/// from one program's final outputs). Neither is established at the delay input (the note, s2).
const CANDIDATES: [f32; 2] = [2.68, 0.135];

#[test]
fn the_digital_delay_is_scale_free_between_the_floor_and_the_cap() {
    // a signal that stays well inside [0.01, 1] at both scales, until its tail reaches the floor
    for filter in FILTERS {
        let db = departure_db(filter, false, 0.2, 2.0);
        assert!(db < -25.0, "{filter:?}: {db:.1} dB");
    }
}

#[test]
fn print_the_departure_of_each_candidate_scale() {
    for analog in [false, true] {
        for amp in [0.05, 0.3] {
            for k in CANDIDATES {
                let db = FILTERS.map(|f| format!("{f:?} {:.1}", departure_db(f, analog, amp, k)));
                println!(
                    "analog {analog} amp {amp} bus/engine {k}: {} dB",
                    db.join(", ")
                );
            }
        }
    }
}

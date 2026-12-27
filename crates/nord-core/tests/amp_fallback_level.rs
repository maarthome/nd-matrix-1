//! Without the OS update file (the CI case) the Amp plays at the level it has with it (D1371).
//!
//! The targets are dBFS RMS of this chain **with** the v1.66 file (`NS4_WAVE_TABLES`), so a run
//! with the file checks the recorded numbers and a run without it checks the stand-in of
//! `fx/drive_fallback.rs` against them.

use nord_core::fx::{amp_drive_firmware_loaded, AmpCabinet, LayerFxChain, ReverbModel};
use std::f32::consts::TAU;

const FS: f32 = 48_000.0;
const DRIVES: [f32; 4] = [0.0, 0.3, 0.7, 1.0];
/// `(amp, variation, two tone dBFS per drive, chord dBFS per drive)`.
type Row = (AmpCabinet, bool, [f64; 4], [f64; 4]);

const TARGETS: [Row; 7] = [
    (
        AmpCabinet::Twin,
        false,
        [-18.50, -17.30, -23.87, -25.71],
        [-12.20, -14.22, -23.25, -25.05],
    ),
    (
        AmpCabinet::Twin,
        true,
        [-15.81, -13.58, -19.33, -21.02],
        [-10.66, -12.22, -20.82, -22.49],
    ),
    (
        AmpCabinet::Jc,
        false,
        [-17.31, -19.73, -30.01, -31.93],
        [-17.53, -20.45, -29.69, -31.57],
    ),
    (
        AmpCabinet::Jc,
        true,
        [-13.66, -15.63, -26.78, -31.47],
        [-14.33, -18.29, -30.42, -34.80],
    ),
    (
        AmpCabinet::Small,
        false,
        [-16.97, -15.69, -22.93, -24.67],
        [-16.00, -17.28, -25.15, -26.88],
    ),
    (
        AmpCabinet::Small,
        true,
        [-12.93, -12.59, -21.96, -23.89],
        [-13.37, -16.66, -24.50, -26.13],
    ),
    (
        AmpCabinet::Off,
        false,
        [-16.48, -14.24, -17.81, -18.96],
        [-12.49, -11.62, -17.30, -18.72],
    ),
];

/// Two tones, 220 Hz and 1.5 kHz, at 0.15 each (-16.5 dBFS RMS).
fn two_tone(t: f32) -> f32 {
    0.15 * ((TAU * 220.0 * t).sin() + (TAU * 1500.0 * t).sin())
}

/// A C major chord of 12 harmonics per note, peak under full scale.
fn chord(t: f32) -> f32 {
    [130.81f32, 164.81, 196.0, 261.63]
        .iter()
        .flat_map(|f| (1..=12).map(move |h| (TAU * f * h as f32 * t).sin() / h as f32))
        .sum::<f32>()
        * 0.12
}

/// `(rms, peak)` in dBFS of half a second of `src` through one layer chain.
fn level(cab: AmpCabinet, variation: bool, drive: f32, src: fn(f32) -> f32) -> (f64, f64) {
    let mut fx = LayerFxChain::new(FS);
    fx.reverb_model = ReverbModel::Off;
    fx.delay_enabled = false;
    fx.comp_enabled = false;
    fx.amp_cabinet = cab;
    fx.amp_variation = variation;
    fx.drive_amount = drive;
    let (mut sum, mut n, mut peak) = (0.0f64, 0.0f64, 0.0f32);
    for k in 0..24_000 {
        let x = src(k as f32 / FS);
        let y = fx.process_frame([x, x])[0];
        peak = peak.max(y.abs());
        if k >= 6_000 {
            sum += f64::from(y).powi(2);
            n += 1.0;
        }
    }
    (10.0 * (sum / n).log10(), 20.0 * f64::from(peak).log10())
}

fn check() {
    let with_file = loaded_after_a_chain();
    // measured: 0.0 dB with the file (rounded targets), 3.2 dB worst without it
    let tolerance = if with_file { 0.1 } else { 4.0 };
    let mut failed = Vec::new();
    for (cab, variation, two, chords) in TARGETS {
        for (src, want) in [(two_tone as fn(f32) -> f32, two), (chord, chords)] {
            for (drive, want) in DRIVES.into_iter().zip(want) {
                let (rms, peak) = level(cab, variation, drive, src);
                if std::env::var_os("NS4_LEVEL_PRINT").is_some() {
                    println!("LEVEL {cab:?} {variation} {drive} {rms:.2} {peak:.2}");
                }
                // the firmware stage itself passes full scale at drive 0 (Twin, +0.2 dBFS)
                if (rms - want).abs() > tolerance || (!with_file && peak >= 0.0) {
                    failed.push(format!(
                        "{cab:?} {variation} {drive}: {rms:.2} dB, want {want}, peak {peak:.2}"
                    ));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// The tables are loaded when the first chain is built.
fn loaded_after_a_chain() -> bool {
    drop(Box::new(LayerFxChain::new(FS)));
    amp_drive_firmware_loaded()
}

/// Runs on a thread with a large stack: the FX chains are big values in a debug build.
#[test]
fn every_amp_and_drive_keeps_its_level_without_the_file_and_never_clips() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(check)
        .unwrap()
        .join()
        .unwrap();
}

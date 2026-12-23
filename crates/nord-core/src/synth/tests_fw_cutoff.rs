//! `SynthLayer::fw_cutoff` (`--synth-fw-cutoff`) as a voice render.

use super::*;
use crate::synth_types::FilterModel;

fn render(model: FilterModel, set: impl Fn(&mut SynthLayer)) -> Vec<f32> {
    let mut s = SynthLayer::new(48_000.0);
    s.chain = SynthChain::FirmwareStrip;
    s.waveform = VaWaveform::Saw;
    s.filter_model = model;
    s.attack_sec = 0.002;
    s.decay_sec = 0.3;
    s.sustain_level = 0.6;
    s.cutoff_hz = 440.0;
    s.cutoff_knob = Some(60);
    s.filter_env_amount = 0.3;
    set(&mut s);
    s.note_on(64, 100);
    (0..4_800).map(|_| s.render_frame()[0]).collect()
}

fn models() -> [FilterModel; 5] {
    [
        FilterModel::Lp12,
        FilterModel::Lp24,
        FilterModel::Ladder24,
        FilterModel::BandPass,
        FilterModel::HighPass,
    ]
}

/// The switch is the knob word plus the semitone envelope with every fitted cutoff factor at 1,
/// on each filter type; the default path differs from it.
#[test]
fn fw_cutoff_is_the_firmware_path_without_the_fitted_factors() {
    for model in models() {
        let new = render(model, |s| s.fw_cutoff = true);
        let by_parts = render(model, |s| {
            s.knob_words = true;
            s.fw_env_law = true;
            s.fw_filter_law = Some(1.0);
        });
        assert_eq!(new, by_parts, "{model:?}");
        assert_ne!(new, render(model, |_| {}), "{model:?}");
        assert!(new.iter().all(|x| x.is_finite()));
    }
}

/// A cutoff LFO stays a semitone factor on the firmware corner: it is not fed back through the
/// display table, and it moves the output.
#[test]
fn fw_cutoff_keeps_the_lfo_on_top_of_the_word() {
    let lfo = |amount: f32| {
        render(FilterModel::Lp24, |s| {
            s.fw_cutoff = true;
            s.lfo_dest = LfoDestination::FilterCutoff;
            s.lfo_amount = amount;
        })
    };
    assert_ne!(lfo(0.0), lfo(0.5));
    assert!(lfo(1.0).iter().all(|x| x.is_finite()));
}

/// The limits apply after every term joined: an LFO trough under 14 Hz that key tracking lifts
/// back into range is not flattened first. 440 Hz, note 84 (+2 octaves), square LFO at its low
/// half: amounts 0.5 and 0.6 give about 44 Hz and 21 Hz, not the same clipped 56 Hz.
#[test]
fn fw_cutoff_does_not_clip_the_lfo_before_key_tracking() {
    let trough = |amount: f32| {
        let mut s = SynthLayer::new(48_000.0);
        s.chain = SynthChain::FirmwareStrip;
        s.waveform = VaWaveform::Saw;
        s.filter_model = FilterModel::Lp24;
        s.cutoff_hz = 440.0;
        s.cutoff_knob = Some(60);
        s.kb_track = 3;
        s.fw_cutoff = true;
        s.lfo_dest = LfoDestination::FilterCutoff;
        s.lfo_shape = LfoShape::Square;
        s.lfo_amount = amount;
        s.lfo_phase = 4.0; // past pi: the low half of the square
        s.note_on(84, 100);
        (0..2_000).map(|_| s.render_frame()[0]).collect::<Vec<_>>()
    };
    assert_ne!(trough(0.5), trough(0.6));
}

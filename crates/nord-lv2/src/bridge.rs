//! In-process bridge between the plugin instance and the full-panel X11 UI.
//!
//! The small LV2 panel talks to the DSP through plain control ports, which can carry layer
//! on/off, levels, master and the program number — about thirty values. The full ND Matrix 1
//! panel (`nord_gui::modern_ui`) edits hundreds of engine parameters that have no ports, so the
//! UI hands whole [`AudioCommand`]s over instead.
//!
//! The transport is LV2 `instance-access` + `data-access` (both standard, both in-process): the
//! host gives the UI this plugin's `LV2_Handle`, the UI asks `extension_data` for
//! [`BRIDGE_URI`], and gets a pointer to the [`UiBridge`] this instance owns. jalv, Ardour,
//! Carla (unbridged) and Zynthian's jalv host all provide those features. A host that does not
//! (or an out-of-process UI, such as MOD-UI's web GUI) simply gets the small port-driven panel.
//!
//! The queue is a bounded lock-free channel: the UI thread sends, `run()` drains. A full queue
//! drops the command rather than blocking the audio thread.

use crossbeam_channel::{bounded, Receiver, Sender};
use nord_gui::audio::AudioCommand;
use std::ffi::{c_void, CStr};

/// `extension_data` URI for [`Interface`]; the UI looks this up through `data-access`.
pub const BRIDGE_URI: &CStr = c"https://github.com/ymatrix1/nord-stage-4-emulator#uibridge";

/// Commands in flight from the panel to the engine. 1024 edits is far more than a human can
/// produce between two `run()` calls; past that the oldest sender simply fails.
const CAPACITY: usize = 1024;

/// One plugin instance's command queue, shared with its UI.
pub struct UiBridge {
    tx: Sender<AudioCommand>,
    rx: Receiver<AudioCommand>,
}

impl UiBridge {
    pub fn new() -> Self {
        let (tx, rx) = bounded(CAPACITY);
        Self { tx, rx }
    }

    /// UI thread: queue one edit. `false` when the queue is full (the edit is dropped).
    pub fn send(&self, cmd: AudioCommand) -> bool {
        self.tx.try_send(cmd).is_ok()
    }

    /// Audio thread: next queued edit, if any. Never blocks, never allocates.
    pub fn try_recv(&self) -> Option<AudioCommand> {
        self.rx.try_recv().ok()
    }

    /// Edits waiting to be applied (tests).
    pub fn pending(&self) -> usize {
        self.rx.len()
    }
}

impl Default for UiBridge {
    fn default() -> Self {
        Self::new()
    }
}

/// `extension_data(BRIDGE_URI)` returns a pointer to this.
#[repr(C)]
pub struct Interface {
    /// Takes the plugin's `LV2_Handle`, returns its bridge (never freed before the plugin).
    pub bridge: unsafe extern "C" fn(*mut c_void) -> *const UiBridge,
}

unsafe impl Sync for Interface {}

#[cfg(test)]
mod tests {
    use super::*;
    use nord_gui::audio::AudioCommand;

    #[test]
    fn round_trips_a_command() {
        let b = UiBridge::new();
        assert!(b.pending() == 0 && b.try_recv().is_none());
        assert!(b.send(AudioCommand::SetMasterVolume(0.5)));
        assert_eq!(b.pending(), 1);
        assert!(matches!(
            b.try_recv(),
            Some(AudioCommand::SetMasterVolume(v)) if (v - 0.5).abs() < f32::EPSILON
        ));
        assert!(b.try_recv().is_none());
    }

    #[test]
    fn drops_when_full_instead_of_blocking() {
        let b = UiBridge::new();
        for _ in 0..CAPACITY {
            assert!(b.send(AudioCommand::SetMasterVolume(1.0)));
        }
        assert!(!b.send(AudioCommand::SetMasterVolume(1.0)));
    }

    #[test]
    fn bridge_uri_matches_the_plugin_uri_namespace() {
        let uri = BRIDGE_URI.to_str().unwrap();
        assert!(uri.starts_with("https://github.com/ymatrix1/nord-stage-4-emulator#"));
    }
}

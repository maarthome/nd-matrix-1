//! The full ND Matrix 1 panel as an LV2 X11 UI.
//!
//! Same renderer as the standalone app and the CLAP/VST3 editor
//! (`nord_gui::modern_ui::render_modern_ui`), embedded into the host's `ui:parent` window with
//! egui-baseview, exactly as the CLAP editor embeds into a DAW window.
//!
//! Panel edits leave the renderer as [`AudioCommand`]s. Instead of squeezing them through the
//! plugin's three dozen control ports, they go straight to the plugin instance through
//! `nord_lv2::bridge` (LV2 `instance-access` + `data-access`), so every control the panel draws
//! reaches the engine. A host without those features gets the small port-driven panel instead
//! (`crate::view`), which is what MOD-UI's web GUI and any out-of-process UI host will see.

use baseview::{Size, WindowHandle, WindowOpenOptions, WindowScalePolicy};
use crossbeam_channel::Receiver;
use egui_baseview::EguiWindow;
use nord_gui::audio::{AudioCommand, AudioHandle};
use nord_gui::library::BackupLibraryState;
use nord_gui::modern_ui::{apply_modern_visuals, render_modern_ui, ModernUiState};
use nord_gui::os_update_panel::OsUpdatePanel;
use nord_gui::panel::Stage4PanelState;
use nord_lv2::bridge::UiBridge;
use raw_window_handle::{HasRawWindowHandle, RawWindowHandle, XcbWindowHandle};

/// Window size the UI asks the host for; the same default the CLAP/VST3 editor opens at.
pub const DEFAULT_SIZE: (u32, u32) = (1280, 820);

/// The GL framebuffer the panel asks X for.
///
/// VERIFIED: `srgb: true` (baseview's default, and what the CLAP editor asks a DAW for) matches
/// **no** GLX framebuffer config on a software GL stack — llvmpipe under Xvfb and under a VNC
/// server, which is how the Zynthian shows a plugin's native GUI. `glXChooseFBConfig` with
/// RGBA8 + depth 24 + stencil 8 + double buffer returns 6 configs without
/// `GLX_FRAMEBUFFER_SRGB_CAPABLE_ARB` and 0 with it, and baseview turns that into a panic that
/// aborts the host. So the panel asks for a plain framebuffer; set `NS4_LV2_SRGB=1` on a machine
/// with a GPU driver that offers one.
pub fn wants_srgb() -> bool {
    std::env::var("NS4_LV2_SRGB").is_ok_and(|v| v == "1")
}

#[cfg(feature = "opengl")]
fn gl_config(choice: crate::glprobe::GlChoice) -> baseview::gl::GlConfig {
    baseview::gl::GlConfig {
        version: (choice.major as u8, choice.minor as u8),
        profile: if choice.core {
            baseview::gl::Profile::Core
        } else {
            baseview::gl::Profile::Compatibility
        },
        srgb: wants_srgb(),
        ..Default::default()
    }
}

/// The host's `ui:parent`: an X11 `Window` id, which baseview takes as an XCB window.
struct Parent(u32);

unsafe impl HasRawWindowHandle for Parent {
    fn raw_window_handle(&self) -> RawWindowHandle {
        let mut handle = XcbWindowHandle::empty();
        handle.window = self.0;
        RawWindowHandle::Xcb(handle)
    }
}

/// Everything one panel window owns, living on baseview's window thread.
struct PanelState {
    panel: Stage4PanelState,
    modern: ModernUiState,
    handle: AudioHandle,
    edits: Receiver<AudioCommand>,
    library: BackupLibraryState,
    os_update: OsUpdatePanel,
    bridge: BridgePtr,
}

/// The plugin instance's queue. The host destroys the UI before the plugin, and the queue itself
/// is lock-free and thread-safe, so the pointer may cross to the window thread.
#[derive(Clone, Copy)]
struct BridgePtr(*const UiBridge);
unsafe impl Send for BridgePtr {}

impl BridgePtr {
    /// Queues one edit for the engine. Drops it if the plugin is gone or the queue is full.
    fn send(self, cmd: AudioCommand) {
        if let Some(b) = unsafe { self.0.as_ref() } {
            b.send(cmd);
        }
    }
}

/// An open panel window. Dropping it closes the window.
pub struct PanelWindow {
    _window: WindowHandle,
}

impl PanelWindow {
    /// Opens the panel inside `parent` (an X11 `Window` id) and binds it to `bridge`.
    ///
    /// `gl` is the context `glprobe` found; asking for one X does not give out makes baseview
    /// panic and abort the host.
    pub fn open(parent: u32, bridge: *const UiBridge, gl: crate::glprobe::GlChoice) -> Self {
        let (handle, edits) = AudioHandle::new();
        let os_update = OsUpdatePanel::new(None, None);
        let state = PanelState {
            panel: Stage4PanelState::default(),
            // `has_firmware_config`: with no Nord OS file registered the panel opens its setup
            // wizard, the same as the standalone app on a fresh machine.
            modern: ModernUiState::new(os_update.is_loaded()),
            handle,
            edits,
            library: BackupLibraryState::new(),
            os_update,
            bridge: BridgePtr(bridge),
        };

        let window = EguiWindow::open_parented(
            &Parent(parent),
            WindowOpenOptions {
                title: String::from("ND Matrix 1"),
                size: Size::new(DEFAULT_SIZE.0 as f64, DEFAULT_SIZE.1 as f64),
                scale: WindowScalePolicy::SystemScaleFactor,
                #[cfg(feature = "opengl")]
                gl_config: Some(gl_config(gl)),
            },
            Default::default(),
            state,
            |ctx: &egui::Context, _queue: &mut egui_baseview::Queue, _state: &mut PanelState| {
                apply_modern_visuals(ctx);
            },
            |ctx: &egui::Context, _queue: &mut egui_baseview::Queue, state: &mut PanelState| {
                let PanelState {
                    panel,
                    modern,
                    handle,
                    edits,
                    library,
                    os_update,
                    bridge,
                } = state;

                library.poll_results(panel, handle);
                render_modern_ui(ctx, panel, modern, handle, library, os_update);

                // Everything the panel just produced goes to the engine in the plugin.
                while let Ok(cmd) = edits.try_recv() {
                    bridge.send(cmd);
                }
            },
        );

        Self { _window: window }
    }

    /// The X11 window baseview created inside the parent, for the host's `widget` out-parameter.
    pub fn window_id(&self) -> Option<u32> {
        match self._window.raw_window_handle() {
            RawWindowHandle::Xcb(h) => Some(h.window),
            RawWindowHandle::Xlib(h) => Some(h.window as u32),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parent_handle_carries_the_x11_window_id() {
        let p = Parent(0x4200_0007);
        match p.raw_window_handle() {
            RawWindowHandle::Xcb(h) => assert_eq!(h.window, 0x4200_0007),
            other => panic!("expected an XCB handle, got {other:?}"),
        }
    }

    #[test]
    fn a_null_bridge_swallows_edits() {
        // No plugin instance (host without instance-access): sending must not panic.
        BridgePtr(std::ptr::null()).send(AudioCommand::SetMasterVolume(0.25));
    }

    #[cfg(feature = "opengl")]
    #[test]
    fn the_framebuffer_asks_for_no_srgb_by_default() {
        // The software GL stack the Zynthian renders with offers no sRGB-capable config.
        let c = gl_config(crate::glprobe::CANDIDATES[0]);
        assert_eq!(c.srgb, wants_srgb());
        assert_eq!(c.version, (3, 2));
    }

    #[test]
    fn default_size_matches_the_daw_editor() {
        assert_eq!(DEFAULT_SIZE, (1280, 820));
    }
}

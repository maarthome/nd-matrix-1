//! X11 GUI for the `nord-lv2` plugin (LV2 `ui:X11UI`, `libnord_lv2_ui.so`).
//!
//! Embeds into the host's window when it passes `ui:parent`, otherwise opens a top-level window.
//! Hosts drive it through `ui:idleInterface` (jalv, Carla, Ardour, Zynthian's UI host). Control
//! values travel as plain `float` port writes; the panel model lives in [`model`].

/// The plugin crate's bundle module (`roms/`, `sounds/`, `programs/`). Re-exported under this
/// name so the shared `library.rs` finds it as `crate::bundle` in both binaries; the statics are
/// this binary's own, filled from the bundle path the host passes to `instantiate`.
pub use nord_lv2::bundle;

#[cfg(target_os = "linux")]
pub mod glprobe;
pub mod layout;
/// The plugin's program-folder rules, shared verbatim so the GUI numbers programs the same way.
#[path = "../../nord-lv2/src/library.rs"]
pub mod library;
pub mod model;
#[cfg(target_os = "linux")]
pub mod panel;
#[cfg(target_os = "linux")]
mod view;
#[cfg(target_os = "linux")]
pub mod xlib;

/// UI URI; must equal the `ui:ui` object in the bundle's `manifest.ttl` (checked by a test).
pub const UI_URI: &std::ffi::CStr = c"https://github.com/ymatrix1/nord-stage-4-emulator#ui";

#[cfg(target_os = "linux")]
mod lv2ui {
    use crate::model::{Ui, HEIGHT, WIDTH};
    use crate::view::View;
    use crate::xlib::Window;
    use std::ffi::{c_char, c_int, c_void, CStr};

    pub type Handle = *mut c_void;
    pub type WriteFn = unsafe extern "C" fn(*mut c_void, u32, u32, u32, *const c_void);

    pub const PARENT_URI: &CStr = c"http://lv2plug.in/ns/extensions/ui#parent";
    pub const RESIZE_URI: &CStr = c"http://lv2plug.in/ns/extensions/ui#resize";
    pub const IDLE_URI: &CStr = c"http://lv2plug.in/ns/extensions/ui#idleInterface";

    /// `LV2_Feature`.
    #[repr(C)]
    pub struct Feature {
        pub uri: *const c_char,
        pub data: *mut c_void,
    }

    /// `LV2UI_Resize`.
    #[repr(C)]
    pub struct Resize {
        pub handle: *mut c_void,
        pub ui_resize: Option<unsafe extern "C" fn(*mut c_void, c_int, c_int) -> c_int>,
    }

    /// `LV2UI_Idle_Interface`.
    #[repr(C)]
    pub struct IdleInterface {
        pub idle: unsafe extern "C" fn(Handle) -> c_int,
    }

    /// `LV2UI_Descriptor`.
    #[repr(C)]
    pub struct Descriptor {
        pub uri: *const c_char,
        pub instantiate: unsafe extern "C" fn(
            *const Descriptor,
            *const c_char,
            *const c_char,
            WriteFn,
            *mut c_void,
            *mut *mut c_void,
            *const *const Feature,
        ) -> Handle,
        pub cleanup: unsafe extern "C" fn(Handle),
        pub port_event: unsafe extern "C" fn(Handle, u32, u32, u32, *const c_void),
        pub extension_data: unsafe extern "C" fn(*const c_char) -> *const c_void,
    }
    unsafe impl Sync for Descriptor {}

    /// `LV2_Extension_Data_Feature` (`data-access`): the plugin's `extension_data`.
    #[repr(C)]
    pub struct DataAccess {
        pub data_access: Option<unsafe extern "C" fn(*const c_char) -> *const c_void>,
    }

    pub const INSTANCE_ACCESS_URI: &CStr = c"http://lv2plug.in/ns/ext/instance-access";
    pub const DATA_ACCESS_URI: &CStr = c"http://lv2plug.in/ns/ext/data-access";

    /// The port-driven panel: layer buttons, levels, master, program.
    pub struct Simple {
        pub view: View,
        pub ui: Ui,
        pub write: WriteFn,
        pub controller: *mut c_void,
    }

    /// Which UI the host got.
    pub enum Instance {
        /// The full ND Matrix 1 panel, bound to the plugin instance in this process. Held only
        /// to keep the window open: it runs itself on baseview's window thread until dropped.
        Panel(#[allow(dead_code)] crate::panel::PanelWindow),
        /// Every other host: control ports only. Boxed, so the enum stays pointer-sized.
        Simple(Box<Simple>),
    }

    /// The plugin instance's command queue, when the host offers `instance-access` and
    /// `data-access` and the plugin answers for `bridge::BRIDGE_URI`.
    ///
    /// # Safety
    /// `features` must be NULL or a valid NULL-terminated `LV2_Feature*` array.
    pub unsafe fn bridge(
        features: *const *const Feature,
    ) -> Result<*const nord_lv2::bridge::UiBridge, &'static str> {
        let Some(handle) = feature(features, INSTANCE_ACCESS_URI) else {
            return Err("the host offers no instance-access");
        };
        let Some(access) =
            feature(features, DATA_ACCESS_URI).and_then(|p| p.cast::<DataAccess>().as_ref())
        else {
            return Err("the host offers no data-access");
        };
        let Some(data_access) = access.data_access else {
            return Err("the host's data-access carries no function");
        };
        let Some(iface) = data_access(nord_lv2::bridge::BRIDGE_URI.as_ptr())
            .cast::<nord_lv2::bridge::Interface>()
            .as_ref()
        else {
            return Err(
                "libnord_lv2.so knows no #uibridge: the two .so files come from different builds",
            );
        };
        let b = (iface.bridge)(handle);
        if b.is_null() {
            return Err("the plugin instance handed out no bridge");
        }
        Ok(b)
    }

    /// Data of the feature `uri` in the host's NULL-terminated array, or NULL.
    ///
    /// # Safety
    /// `features` must be NULL or a valid NULL-terminated `LV2_Feature*` array.
    pub unsafe fn feature(features: *const *const Feature, uri: &CStr) -> Option<*mut c_void> {
        if features.is_null() {
            return None;
        }
        let mut i = 0;
        loop {
            let f = *features.add(i);
            if f.is_null() {
                return None;
            }
            if !(*f).uri.is_null() && CStr::from_ptr((*f).uri) == uri {
                return Some((*f).data);
            }
            i += 1;
        }
    }

    unsafe extern "C" fn instantiate(
        _d: *const Descriptor,
        _plugin_uri: *const c_char,
        bundle_path: *const c_char,
        write: WriteFn,
        controller: *mut c_void,
        widget: *mut *mut c_void,
        features: *const *const Feature,
    ) -> Handle {
        // roms/, sounds/ and programs/ next to the .so travel with the bundle.
        crate::bundle::remember(bundle_path);
        crate::bundle::ensure_dirs();

        // ui:parent carries the X11 Window id itself in the pointer value.
        let parent = feature(features, PARENT_URI).map(|p| p as Window);

        // Full panel: the host embeds us and lets us reach the plugin instance in this process.
        let bridged = bridge(features);
        // baseview panics if X cannot give it the GL it wants, and that panic crosses this
        // extern "C" frame: it aborts the host (jalv dies with SIGABRT and the Zynthian restarts
        // it in a loop). Ask GLX the same questions first and keep the small panel if the answer
        // is no.
        let gl = crate::glprobe::can_open_gl_window(crate::panel::wants_srgb());
        match (parent, &bridged, &gl) {
            (Some(_), Ok(_), Ok(gl)) => eprintln!(
                "nd-matrix-1 LV2 UI: full panel (OpenGL {}.{} {}, sRGB {})",
                gl.major,
                gl.minor,
                if gl.core { "core" } else { "compatibility" },
                if gl.srgb { "on" } else { "off" }
            ),
            (None, _, _) => eprintln!(
                "nd-matrix-1 LV2 UI: small panel, because the host passed no ui:parent window"
            ),
            (Some(_), Err(why), _) => eprintln!("nd-matrix-1 LV2 UI: small panel, because {why}"),
            (Some(_), Ok(_), Err(why)) => eprintln!(
                "nd-matrix-1 LV2 UI: small panel, because DISPLAY={} cannot give the panel an \
                 OpenGL window: {why}",
                crate::glprobe::display_name()
            ),
        }
        if let (Some(parent), Ok(b), Ok(gl)) = (parent, bridged, gl) {
            let window = crate::panel::PanelWindow::open(parent as u32, b, gl);
            if !widget.is_null() {
                *widget = window.window_id().unwrap_or(parent as u32) as *mut c_void;
            }
            if let Some(r) = feature(features, RESIZE_URI).and_then(|p| p.cast::<Resize>().as_ref())
            {
                if let Some(f) = r.ui_resize {
                    let (w, h) = crate::panel::DEFAULT_SIZE;
                    f(r.handle, w as c_int, h as c_int);
                }
            }
            return Box::into_raw(Box::new(Instance::Panel(window))).cast();
        }

        let Some(view) = View::open(parent) else {
            return std::ptr::null_mut();
        };
        if !widget.is_null() {
            *widget = view.window as *mut c_void;
        }
        if let Some(r) = feature(features, RESIZE_URI).and_then(|p| p.cast::<Resize>().as_ref()) {
            if let Some(f) = r.ui_resize {
                f(r.handle, WIDTH, HEIGHT);
            }
        }
        let programs = crate::library::program_dir()
            .map(|d| crate::library::list_programs(&d))
            .unwrap_or_default()
            .iter()
            .map(|p| crate::library::display_name(p))
            .collect();
        let inst = Box::new(Instance::Simple(Box::new(Simple {
            view,
            ui: Ui::with_programs(programs),
            write,
            controller,
        })));
        Box::into_raw(inst).cast()
    }

    unsafe extern "C" fn cleanup(h: Handle) {
        if !h.is_null() {
            drop(Box::from_raw(h.cast::<Instance>()));
        }
    }

    /// Host → UI: control port values (format 0 = plain float), inputs and the plugin's outputs.
    unsafe extern "C" fn port_event(
        h: Handle,
        port: u32,
        size: u32,
        format: u32,
        buf: *const c_void,
    ) {
        let Some(Instance::Simple(inst)) = h.cast::<Instance>().as_mut() else {
            return;
        };
        if format != 0 || size != 4 || buf.is_null() {
            return;
        }
        let (redraw, sync) = inst.ui.host_value(port, *buf.cast::<f32>());
        if let Some((p, v)) = sync {
            (inst.write)(inst.controller, p, 4, 0, (&v as *const f32).cast());
        }
        inst.view.dirty |= redraw;
    }

    unsafe extern "C" fn idle(h: Handle) -> c_int {
        let inst = match h.cast::<Instance>().as_mut() {
            // The panel runs on baseview's own window thread; nothing to pump here.
            Some(Instance::Panel(_)) => return 0,
            Some(Instance::Simple(s)) => s,
            None => return 1,
        };
        let Simple {
            view,
            ui,
            write,
            controller,
        } = inst.as_mut();
        view.pump(|input| match ui.input(input) {
            Some((port, v)) => {
                write(*controller, port, 4, 0, (&v as *const f32).cast());
                true
            }
            None => false,
        });
        ui.tick();
        if view.dirty {
            view.draw(ui);
        }
        // Non-zero tells the host the (top-level) window was closed.
        c_int::from(view.closed)
    }

    pub static IDLE: IdleInterface = IdleInterface { idle };

    unsafe extern "C" fn extension_data(uri: *const c_char) -> *const c_void {
        if !uri.is_null() && CStr::from_ptr(uri) == IDLE_URI {
            (&IDLE as *const IdleInterface).cast()
        } else {
            std::ptr::null()
        }
    }

    pub static DESCRIPTOR: Descriptor = Descriptor {
        uri: crate::UI_URI.as_ptr(),
        instantiate,
        cleanup,
        port_event,
        extension_data,
    };

    /// LV2 UI entry point.
    #[no_mangle]
    pub extern "C" fn lv2ui_descriptor(index: u32) -> *const Descriptor {
        if index == 0 {
            &DESCRIPTOR
        } else {
            std::ptr::null()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::sync::Mutex;

        static WRITES: Mutex<Vec<(u32, f32)>> = Mutex::new(Vec::new());

        unsafe extern "C" fn record(
            _c: *mut c_void,
            port: u32,
            size: u32,
            fmt: u32,
            buf: *const c_void,
        ) {
            assert_eq!((size, fmt), (4, 0));
            WRITES.lock().unwrap().push((port, *buf.cast::<f32>()));
        }

        #[test]
        fn descriptor_and_extension_data() {
            let d = unsafe { &*lv2ui_descriptor(0) };
            assert!(lv2ui_descriptor(1).is_null());
            assert_eq!(unsafe { CStr::from_ptr(d.uri) }, crate::UI_URI);
            let idle = unsafe { (d.extension_data)(IDLE_URI.as_ptr()) };
            assert_eq!(idle, (&IDLE as *const IdleInterface).cast());
            assert!(unsafe { (d.extension_data)(PARENT_URI.as_ptr()) }.is_null());
        }

        /// Full host round trip on a real X server (`xvfb-run`); returns early without one.
        #[test]
        fn instantiate_port_event_idle_cleanup() {
            let _x = crate::view::X_TEST_LOCK
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let d = unsafe { &*lv2ui_descriptor(0) };
            let mut widget: *mut c_void = std::ptr::null_mut();
            let feats: [*const Feature; 1] = [std::ptr::null()];
            let h = unsafe {
                (d.instantiate)(
                    d,
                    std::ptr::null(),
                    std::ptr::null(),
                    record,
                    std::ptr::null_mut(),
                    &mut widget,
                    feats.as_ptr(),
                )
            };
            if h.is_null() {
                assert!(std::env::var_os("DISPLAY").is_none());
                return;
            }
            assert!(!widget.is_null());
            unsafe {
                let v = 0.25f32;
                (d.port_event)(h, 13, 4, 0, (&v as *const f32).cast());
                let Instance::Simple(inst) = &mut *h.cast::<Instance>() else {
                    panic!("no instance-access feature was offered: expected the simple panel");
                };
                assert_eq!(inst.ui.values[13], 0.25);
                assert!(inst.view.dirty);
                assert_eq!((IDLE.idle)(h), 0);
                assert!(!inst.view.dirty);
                // a click on Organ B goes back to the host through write_function
                let c = inst.ui.controls[2];
                let change = inst.ui.input(crate::model::Input::Press {
                    x: c.cx,
                    y: c.cy,
                    button: 1,
                    fine: false,
                });
                let (port, val) = change.unwrap();
                (inst.write)(inst.controller, port, 4, 0, (&val as *const f32).cast());
                (d.cleanup)(h);
            }
            assert_eq!(WRITES.lock().unwrap().last(), Some(&(7, 1.0)));
        }
    }
}

#[cfg(test)]
mod tests {
    const MANIFEST: &str = include_str!("../../nord-lv2/bundle/nord-stage4.lv2/manifest.ttl");

    #[test]
    fn manifest_declares_this_ui() {
        let uri = super::UI_URI.to_str().unwrap();
        assert!(MANIFEST.contains(&format!("ui:ui <{uri}>")));
        assert!(MANIFEST.contains(&format!("<{uri}>\n    a ui:X11UI")));
        assert!(MANIFEST.contains("ui:binary <libnord_lv2_ui.so>"));
        assert!(MANIFEST.contains("lv2:extensionData ui:idleInterface"));
    }
}

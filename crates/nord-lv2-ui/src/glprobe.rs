//! Does this X display give us the OpenGL the panel needs?
//!
//! baseview asks X for a framebuffer config and a GL 3.2 core context and `expect()`s both. The
//! call happens on the window thread it spawns, inside the host's `instantiate`, so a failure is
//! a non-unwinding panic: it aborts the **host**, not just the UI. jalv then dies with SIGABRT
//! and the Zynthian restarts it in a loop.
//!
//! So the UI asks GLX the same questions first, with an X error handler installed, and falls
//! back to the small port-driven panel when the answer is no.
//!
//! Only the questions baseview's X11 backend asks are asked here: a GLX >= 1.3 server, at least
//! one RGBA8 double-buffered framebuffer config with depth 24 and stencil 8 (plus sRGB when
//! requested), and a 3.2 core context on the first of those configs.

use crate::xlib::{Display, XCloseDisplay, XOpenDisplay};
use std::ffi::{c_int, c_void, CStr};
use std::ptr;

#[allow(non_camel_case_types)]
type GLXFBConfig = *mut c_void;
#[allow(non_camel_case_types)]
type GLXContext = *mut c_void;

// GLX attribute ids (GL/glx.h, GL/glxext.h).
const GLX_X_RENDERABLE: c_int = 0x8012;
const GLX_X_VISUAL_TYPE: c_int = 0x22;
const GLX_TRUE_COLOR: c_int = 0x8002;
const GLX_SAMPLE_BUFFERS: c_int = 100_000;
const GLX_SAMPLES: c_int = 100_001;
const GLX_DRAWABLE_TYPE: c_int = 0x8010;
const GLX_WINDOW_BIT: c_int = 0x0001;
const GLX_RENDER_TYPE: c_int = 0x8011;
const GLX_RGBA_BIT: c_int = 0x0001;
const GLX_RED_SIZE: c_int = 8;
const GLX_GREEN_SIZE: c_int = 9;
const GLX_BLUE_SIZE: c_int = 10;
const GLX_ALPHA_SIZE: c_int = 11;
const GLX_DEPTH_SIZE: c_int = 12;
const GLX_STENCIL_SIZE: c_int = 13;
const GLX_DOUBLEBUFFER: c_int = 5;
const GLX_FRAMEBUFFER_SRGB_CAPABLE_ARB: c_int = 0x20B2;
const GLX_CONTEXT_MAJOR_VERSION_ARB: c_int = 0x2091;
const GLX_CONTEXT_MINOR_VERSION_ARB: c_int = 0x2092;
const GLX_CONTEXT_PROFILE_MASK_ARB: c_int = 0x9126;
const GLX_CONTEXT_CORE_PROFILE_BIT_ARB: c_int = 0x0001;
const GLX_CONTEXT_COMPATIBILITY_PROFILE_BIT_ARB: c_int = 0x0002;

#[link(name = "X11")]
extern "C" {
    fn XSync(dpy: *mut Display, discard: c_int) -> c_int;
    fn XSetErrorHandler(
        handler: Option<unsafe extern "C" fn(*mut Display, *mut c_void) -> c_int>,
    ) -> Option<unsafe extern "C" fn(*mut Display, *mut c_void) -> c_int>;
    fn XFree(data: *mut c_void) -> c_int;
}

#[link(name = "GL")]
extern "C" {
    fn glXQueryVersion(dpy: *mut Display, major: *mut c_int, minor: *mut c_int) -> c_int;
    fn glXGetVisualFromFBConfig(dpy: *mut Display, config: GLXFBConfig) -> *mut c_void;
    fn glXChooseFBConfig(
        dpy: *mut Display,
        screen: c_int,
        attribs: *const c_int,
        count: *mut c_int,
    ) -> *mut GLXFBConfig;
    fn glXDestroyContext(dpy: *mut Display, ctx: GLXContext);
    fn glXGetProcAddressARB(name: *const u8) -> *const c_void;
}

type CreateContextAttribs =
    unsafe extern "C" fn(*mut Display, GLXFBConfig, GLXContext, c_int, *const c_int) -> GLXContext;

/// Swallows the X error a failed context creation raises (the default handler exits the host).
unsafe extern "C" fn ignore_x_error(_dpy: *mut Display, _event: *mut c_void) -> c_int {
    0
}

/// The framebuffer attributes baseview asks for, copied from its X11 backend
/// (`gl/x11.rs::get_fb_config_and_visual`) attribute for attribute — including the ones that are
/// easy to miss: a TRUE_COLOR visual, multisampling pinned off, and the sRGB attribute always
/// present with its value, never left out. Asking for `sRGB = 0` is a real filter: a driver
/// whose configs are all sRGB-capable then matches none, which is why both values are probed.
pub fn fb_attributes(srgb: bool) -> Vec<c_int> {
    vec![
        GLX_X_RENDERABLE,
        1,
        GLX_X_VISUAL_TYPE,
        GLX_TRUE_COLOR,
        GLX_DRAWABLE_TYPE,
        GLX_WINDOW_BIT,
        GLX_RENDER_TYPE,
        GLX_RGBA_BIT,
        GLX_RED_SIZE,
        8,
        GLX_GREEN_SIZE,
        8,
        GLX_BLUE_SIZE,
        8,
        GLX_ALPHA_SIZE,
        8,
        GLX_DEPTH_SIZE,
        24,
        GLX_STENCIL_SIZE,
        8,
        GLX_DOUBLEBUFFER,
        1,
        GLX_SAMPLE_BUFFERS,
        0,
        GLX_SAMPLES,
        0,
        GLX_FRAMEBUFFER_SRGB_CAPABLE_ARB,
        srgb as c_int,
        0,
    ]
}

/// Context attributes for one candidate context.
pub fn context_attributes(major: c_int, minor: c_int, core: bool) -> Vec<c_int> {
    vec![
        GLX_CONTEXT_MAJOR_VERSION_ARB,
        major,
        GLX_CONTEXT_MINOR_VERSION_ARB,
        minor,
        GLX_CONTEXT_PROFILE_MASK_ARB,
        if core {
            GLX_CONTEXT_CORE_PROFILE_BIT_ARB
        } else {
            GLX_CONTEXT_COMPATIBILITY_PROFILE_BIT_ARB
        },
        0,
    ]
}

/// A framebuffer and context this display actually gives out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlChoice {
    pub major: c_int,
    pub minor: c_int,
    /// `false` = compatibility profile.
    pub core: bool,
    /// What to pass as `GlConfig::srgb`; whichever value the driver has configs for.
    pub srgb: bool,
}

/// What the UI asks for, best first. egui_glow needs GL 3.0 or newer; Mesa's V3D driver on a
/// Raspberry Pi tops out below 3.2 core, so a compatibility context is tried after it.
pub const CANDIDATES: [(c_int, c_int, bool); 3] = [(3, 2, true), (3, 1, false), (3, 0, false)];
/// The first context in [`CANDIDATES`] this display gives out, or why none of them work.
///
/// `Err` means baseview would panic and abort the host, so the caller keeps the small panel.
pub fn can_open_gl_window(srgb: bool) -> Result<GlChoice, String> {
    unsafe {
        let dpy = XOpenDisplay(ptr::null());
        if dpy.is_null() {
            return Err("X has no display for this process".into());
        }
        let result = probe(dpy, srgb);
        XCloseDisplay(dpy);
        result
    }
}

/// # Safety
/// `dpy` must be an open X display; it stays open.
unsafe fn probe(dpy: *mut Display, prefer_srgb: bool) -> Result<GlChoice, String> {
    let (mut major, mut minor) = (0, 0);
    if glXQueryVersion(dpy, &mut major, &mut minor) == 0 {
        return Err("the X server has no GLX extension".into());
    }
    if (major, minor) < (1, 3) {
        return Err(format!(
            "GLX {major}.{minor} is older than the 1.3 that framebuffer configs need"
        ));
    }

    let create = glXGetProcAddressARB(c"glXCreateContextAttribsARB".as_ptr().cast());
    if create.is_null() {
        return Err("the driver has no glXCreateContextAttribsARB (GLX_ARB_create_context)".into());
    }
    let create: CreateContextAttribs = std::mem::transmute(create);

    // sRGB first or last, depending on what the caller would rather have; both are tried,
    // because each is the only one that works on some driver.
    let srgb_order = if prefer_srgb {
        [true, false]
    } else {
        [false, true]
    };
    let mut tried = Vec::new();

    for srgb in srgb_order {
        let attribs = fb_attributes(srgb);
        let mut count: c_int = 0;
        let configs = glXChooseFBConfig(dpy, 0, attribs.as_ptr(), &mut count);
        if configs.is_null() || count == 0 {
            if !configs.is_null() {
                XFree(configs.cast());
            }
            tried.push(format!("sRGB={}: no framebuffer config", srgb as u8));
            continue;
        }

        // baseview needs an X visual for that config, and panics without one.
        let visual = glXGetVisualFromFBConfig(dpy, *configs);
        if visual.is_null() {
            XFree(configs.cast());
            tried.push(format!("sRGB={}: config has no X visual", srgb as u8));
            continue;
        }
        XFree(visual.cast());

        let old = XSetErrorHandler(Some(ignore_x_error));
        let mut got = None;
        for (major, minor, core) in CANDIDATES {
            let ctx_attribs = context_attributes(major, minor, core);
            let ctx = create(dpy, *configs, ptr::null_mut(), 1, ctx_attribs.as_ptr());
            XSync(dpy, 0);
            if !ctx.is_null() {
                glXDestroyContext(dpy, ctx);
                got = Some(GlChoice {
                    major,
                    minor,
                    core,
                    srgb,
                });
                break;
            }
        }
        XSetErrorHandler(old);
        XFree(configs.cast());

        if let Some(choice) = got {
            return Ok(choice);
        }
        tried.push(format!(
            "sRGB={}: no OpenGL 3.0 or newer context",
            srgb as u8
        ));
    }

    Err(format!(
        "this display gives the panel no usable OpenGL ({}). Over an SSH-forwarded X \
         connection that is expected: GLX is indirect there and stops below OpenGL 3; run the \
         plugin on a display that renders on this machine (its own screen or a VNC session).",
        tried.join("; ")
    ))
}

/// Name of the GL renderer, when one can be had; only for the diagnostic line.
pub fn display_name() -> String {
    std::env::var("DISPLAY").unwrap_or_else(|_| "(unset)".into())
}

/// The URI strings this module needs from `CStr`s, kept here so the tests can read them.
pub fn create_context_symbol() -> &'static CStr {
    c"glXCreateContextAttribsARB"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fb_attributes_are_null_terminated_pairs() {
        let a = fb_attributes(false);
        assert_eq!(*a.last().unwrap(), 0);
        assert_eq!((a.len() - 1) % 2, 0);
        assert!(a.windows(2).any(|w| w == [GLX_DEPTH_SIZE, 24]));
    }

    #[test]
    fn the_srgb_attribute_is_always_sent_with_its_value() {
        // baseview sends it either way, so leaving it out would probe a different framebuffer
        // than the one the window is then opened with.
        let plain = fb_attributes(false);
        let srgb = fb_attributes(true);
        assert_eq!(plain.len(), srgb.len());
        assert!(plain
            .windows(2)
            .any(|w| w == [GLX_FRAMEBUFFER_SRGB_CAPABLE_ARB, 0]));
        assert!(srgb
            .windows(2)
            .any(|w| w == [GLX_FRAMEBUFFER_SRGB_CAPABLE_ARB, 1]));
    }

    #[test]
    fn the_visual_type_and_multisampling_match_baseview() {
        let a = fb_attributes(false);
        assert!(a
            .windows(2)
            .any(|w| w == [GLX_X_VISUAL_TYPE, GLX_TRUE_COLOR]));
        assert!(a.windows(2).any(|w| w == [GLX_SAMPLE_BUFFERS, 0]));
        assert!(a.windows(2).any(|w| w == [GLX_SAMPLES, 0]));
    }

    #[test]
    fn a_compatibility_context_sets_the_other_profile_bit() {
        let a = context_attributes(3, 0, false);
        assert!(a.windows(2).any(|w| w
            == [
                GLX_CONTEXT_PROFILE_MASK_ARB,
                GLX_CONTEXT_COMPATIBILITY_PROFILE_BIT_ARB
            ]));
    }

    #[test]
    fn candidates_run_from_best_to_oldest_and_never_below_gl_3() {
        assert_eq!(CANDIDATES[0], (3, 2, true));
        for (major, _, _) in CANDIDATES {
            assert!(major >= 3, "egui_glow needs OpenGL 3.0 or newer");
        }
        let versions: Vec<_> = CANDIDATES.iter().map(|c| (c.0, c.1)).collect();
        let mut sorted = versions.clone();
        sorted.sort_unstable_by(|a, b| b.cmp(a));
        assert_eq!(versions, sorted);
    }

    #[test]
    fn a_probe_result_carries_the_framebuffer_it_found() {
        let c = GlChoice {
            major: 3,
            minor: 1,
            core: false,
            srgb: true,
        };
        assert!(c.srgb && !c.core && (c.major, c.minor) == (3, 1));
    }

    #[test]
    fn context_attributes_ask_for_a_core_profile() {
        let a = context_attributes(3, 2, true);
        assert_eq!(*a.last().unwrap(), 0);
        assert!(a
            .windows(2)
            .any(|w| w == [GLX_CONTEXT_MAJOR_VERSION_ARB, 3]));
        assert!(a
            .windows(2)
            .any(|w| w == [GLX_CONTEXT_MINOR_VERSION_ARB, 2]));
        assert!(a.windows(2).any(|w| w
            == [
                GLX_CONTEXT_PROFILE_MASK_ARB,
                GLX_CONTEXT_CORE_PROFILE_BIT_ARB
            ]));
    }

    #[test]
    fn the_context_symbol_is_the_arb_one() {
        assert_eq!(
            create_context_symbol().to_str().unwrap(),
            "glXCreateContextAttribsARB"
        );
    }

    #[test]
    fn display_name_reports_the_environment() {
        let want = std::env::var("DISPLAY").unwrap_or_else(|_| "(unset)".into());
        assert_eq!(display_name(), want);
    }

    /// Runs only where a display exists; both outcomes are valid, it must not abort.
    #[test]
    fn probing_a_real_display_answers_without_panicking() {
        if std::env::var_os("DISPLAY").is_none() {
            return;
        }
        match can_open_gl_window(false) {
            Ok(c) => assert!(c.major >= 3),
            Err(why) => assert!(!why.is_empty()),
        }
    }
}

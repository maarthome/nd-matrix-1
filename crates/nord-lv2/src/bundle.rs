//! Data that travels with the LV2 bundle: `roms/`, `sounds/`, `programs/`.
//!
//! The Nord OS update file and the `.ns4b` sound bank are the user's own files and are never
//! shipped (D20, D22), but they do not have to live in `~/.config/ns4` on every machine: drop
//! them into the bundle and `rsync` carries them to the pi-Stomp, the Zynthian and PiPedal with
//! the plugin.
//!
//! ```text
//! nord-stage4.lv2/
//!   libnord_lv2.so  libnord_lv2_ui.so  manifest.ttl  nord-stage4.ttl
//!   roms/      <- the Nord OS update file (.zip / .exe / .bin / .dmg), first one found
//!   sounds/    <- the sound bank (.ns4b), first one found
//!   programs/  <- .ns4p programs the `program` port steps through
//! ```
//!
//! Precedence everywhere: the environment variable first (it overrides a deployment), then the
//! bundle, then the path saved by `ns4 firmware set` / `ns4 library set`.

use std::ffi::CStr;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const ROMS_DIR: &str = "roms";
pub const SOUNDS_DIR: &str = "sounds";
pub const PROGRAMS_DIR: &str = "programs";

/// Extensions a Nord OS update file arrives as.
pub const ROM_EXTENSIONS: [&str; 4] = ["zip", "exe", "bin", "dmg"];

/// Sound archives the library reads: a full backup and a Sound Manager bundle. Loose `.npno`
/// pianos and `.nsmp4` samples are entries *inside* these, not files of their own.
pub const LIBRARY_EXTENSIONS: [&str; 2] = ["ns4b", "ns4pbundle"];

static BUNDLE: OnceLock<PathBuf> = OnceLock::new();

/// Remembers the bundle path the host passed to `instantiate`. The first call wins; later
/// instances of the same plugin in one process share it.
///
/// # Safety
/// `path` must be NULL or a valid NUL-terminated C string.
pub unsafe fn remember(path: *const std::ffi::c_char) {
    if path.is_null() {
        return;
    }
    let Ok(s) = CStr::from_ptr(path).to_str() else {
        return;
    };
    if s.is_empty() {
        return;
    }
    let _ = BUNDLE.set(PathBuf::from(s));
}

/// The bundle directory, once a host has told us where it is.
pub fn dir() -> Option<&'static Path> {
    BUNDLE.get().map(PathBuf::as_path)
}

/// Creates `roms/`, `sounds/` and `programs/` in the bundle when they are missing, so there is
/// somewhere to drop the files. A read-only bundle (a system-wide install) is left alone.
pub fn ensure_dirs() {
    let Some(base) = dir() else {
        return;
    };
    for name in [ROMS_DIR, SOUNDS_DIR, PROGRAMS_DIR] {
        let _ = std::fs::create_dir_all(base.join(name));
    }
}

/// First file directly inside `dir` whose extension is in `exts`, in sorted order so a folder
/// with two banks always resolves to the same one.
pub fn first_file(dir: &Path, exts: &[&str]) -> Option<PathBuf> {
    all_files(dir, exts).into_iter().next()
}

/// Every file directly inside `dir` whose extension is in `exts`, sorted by path.
pub fn all_files(dir: &Path, exts: &[&str]) -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut hits: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| exts.iter().any(|w| e.eq_ignore_ascii_case(w)))
        })
        .collect();
    hits.sort();
    hits
}

/// The Nord OS update file in the bundle's `roms/`.
pub fn rom() -> Option<PathBuf> {
    first_file(&dir()?.join(ROMS_DIR), &ROM_EXTENSIONS)
}

/// The first sound archive in the bundle's `sounds/`.
pub fn library() -> Option<PathBuf> {
    libraries().into_iter().next()
}

/// Every sound archive in the bundle's `sounds/`, sorted: the first is the primary bank, the
/// rest are merged into the catalog the way "Merge bank" does in the app.
pub fn libraries() -> Vec<PathBuf> {
    let Some(dir) = dir() else {
        return Vec::new();
    };
    all_files(&dir.join(SOUNDS_DIR), &LIBRARY_EXTENSIONS)
}

/// The bundle's `programs/`, when it exists.
pub fn programs() -> Option<PathBuf> {
    let p = dir()?.join(PROGRAMS_DIR);
    p.is_dir().then_some(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("ns4-bundle-test-{name}"));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn first_file_picks_a_wanted_extension_ignoring_case() {
        let d = tmp("ext");
        std::fs::write(d.join("notes.txt"), b"x").unwrap();
        std::fs::write(d.join("OS168.ZIP"), b"x").unwrap();
        assert_eq!(
            first_file(&d, &ROM_EXTENSIONS),
            Some(d.join("OS168.ZIP")),
            "the .txt must be ignored and the extension matched case-insensitively"
        );
    }

    #[test]
    fn first_file_is_stable_when_several_match() {
        let d = tmp("order");
        for n in ["b.ns4b", "a.ns4b", "c.ns4b"] {
            std::fs::write(d.join(n), b"x").unwrap();
        }
        assert_eq!(first_file(&d, &["ns4b"]), Some(d.join("a.ns4b")));
    }

    #[test]
    fn a_sound_manager_bundle_counts_as_a_library() {
        let d = tmp("bundles");
        std::fs::write(d.join("pack.ns4pbundle"), b"x").unwrap();
        std::fs::write(d.join("bank.ns4b"), b"x").unwrap();
        std::fs::write(d.join("piano.npno"), b"x").unwrap();
        let found = all_files(&d, &LIBRARY_EXTENSIONS);
        assert_eq!(
            found,
            vec![d.join("bank.ns4b"), d.join("pack.ns4pbundle")],
            "both archives, sorted; a loose .npno is not an archive"
        );
    }

    #[test]
    fn first_file_on_a_missing_directory_is_none() {
        assert_eq!(first_file(Path::new("/no/such/dir"), &["ns4b"]), None);
    }

    #[test]
    fn directory_names_are_the_documented_ones() {
        assert_eq!(
            (ROMS_DIR, SOUNDS_DIR, PROGRAMS_DIR),
            ("roms", "sounds", "programs")
        );
    }

    #[test]
    fn a_null_bundle_path_is_ignored() {
        unsafe { remember(std::ptr::null()) };
        // dir() is whatever another test set; the point is that this call does not panic.
        let _ = dir();
    }
}

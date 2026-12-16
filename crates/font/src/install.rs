//! Embedded-font extraction and fontconfig registration.
//!
//! App-local fonts reach cairo's toy text API and Pango by being
//! extracted to disk and registered with the process's fontconfig
//! config. Every step fails soft - without the family the text
//! falls back to the theme font.

use fontconfig_sys as fc;
use smearor_commons_xdg::AppDirs;
use smearor_commons_xdg::AppName;
use std::ffi::CString;
use std::fs::create_dir_all;
use std::fs::metadata;
use std::fs::write;
use std::path::Path;
use tracing::warn;

/// Extracts the `(name, bytes)` fonts into `dir` and registers
/// each file with fontconfig - the family then resolves for
/// cairo's toy text API and for Pango widgets.
///
/// `dir` is the app's font cache (e.g. `AppDirs::cache_dir` joined
/// with `fonts`); it is created when missing. Files already on
/// disk are only rewritten when their size no longer matches.
pub fn install(dir: &Path, fonts: &[(&str, &[u8])]) {
    if let Err(error) = create_dir_all(dir) {
        warn!(%error, dir = %dir.display(), "font cache dir unavailable - text falls back to the theme font");
        return;
    }
    let Some(config) = current_config() else { return };
    for (name, bytes) in fonts {
        let path = dir.join(name);
        let stale = metadata(&path).map(|meta| meta.len() != bytes.len() as u64).unwrap_or(true);
        if stale && let Err(error) = write(&path, bytes) {
            warn!(%error, %name, "font extraction failed");
            continue;
        }
        if !add_file(config, &path) {
            warn!(%name, "fontconfig refused the font");
        }
    }
}

/// Extracts the `(name, bytes)` fonts into the app's font cache
/// (`~/.cache/<app>/fonts`, see [`AppDirs::cache_dir_or_default`])
/// and registers each file with fontconfig - the usual entry point;
/// [`install`] takes an explicit `dir` for nonstandard layouts.
pub fn install_app(app: impl Into<AppName>, fonts: &[(&str, &[u8])]) {
    install(&AppDirs::new(app.into()).cache_dir_or_default().join("fonts"), fonts);
}

/// Registers an on-disk font `dir` with fontconfig - the bundled-
/// resources layout where the fonts ship as files rather than
/// embedded bytes. A missing directory is non-fatal.
pub fn install_dir(dir: &Path) {
    if !dir.is_dir() {
        warn!(dir = %dir.display(), "bundled font directory missing; falling back to system fonts");
        return;
    }
    let Some(config) = current_config() else { return };
    let Ok(path) = CString::new(dir.as_os_str().to_string_lossy().as_bytes()) else {
        warn!(dir = %dir.display(), "font path is not valid UTF-8; falling back to system fonts");
        return;
    };
    if unsafe { fc::FcConfigAppFontAddDir(config, path.as_ptr().cast()) } == 0 {
        warn!(dir = %dir.display(), "font directory registration failed");
    }
}

/// The process's current fontconfig config - `None` (with a
/// warning) when fontconfig is not initialized.
fn current_config() -> Option<*mut fc::FcConfig> {
    let config = unsafe { fc::FcConfigGetCurrent() };
    if config.is_null() {
        warn!("no fontconfig config - text falls back to the theme font");
        return None;
    }
    Some(config)
}

/// Registers one extracted font file - `false` when fontconfig
/// refused it or the path is not representable.
fn add_file(config: *mut fc::FcConfig, path: &Path) -> bool {
    let Ok(path_str) = CString::new(path.as_os_str().to_string_lossy().as_bytes()) else {
        return false;
    };
    let added = unsafe { fc::FcConfigAppFontAddFile(config, path_str.as_ptr().cast()) };
    added != 0
}

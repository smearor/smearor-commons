use crate::AppName;
use std::path::PathBuf;

/// Per-app XDG base directories resolved on demand.
///
/// Every method returns `Option` - a base directory is `None` when its
/// environment variable is unset and there is no fallback (`XDG_RUNTIME_DIR`)
/// or `HOME` is unavailable. Resolution happens per call, so tests and
/// long-running processes pick up environment changes.
///
/// Created once per process; cheap to clone for sharing.
#[derive(Debug, Clone)]
pub struct AppDirs {
    /// The app name forming the per-app path segment.
    app: AppName,
}

impl AppDirs {
    /// Creates the resolver for `app`.
    pub fn new(app: impl Into<AppName>) -> Self {
        Self { app: app.into() }
    }

    /// The app name.
    pub fn app(&self) -> &AppName {
        &self.app
    }

    /// `$XDG_CONFIG_HOME/<app>`, falling back to `~/.config/<app>`.
    pub fn config_dir(&self) -> Option<PathBuf> {
        self.base("XDG_CONFIG_HOME", ".config")
    }

    /// `$XDG_DATA_HOME/<app>`, falling back to `~/.local/share/<app>`.
    pub fn data_dir(&self) -> Option<PathBuf> {
        self.base("XDG_DATA_HOME", ".local/share")
    }

    /// `$XDG_STATE_HOME/<app>`, falling back to `~/.local/state/<app>`.
    pub fn state_dir(&self) -> Option<PathBuf> {
        self.base("XDG_STATE_HOME", ".local/state")
    }

    /// `$XDG_CACHE_HOME/<app>`, falling back to `~/.cache/<app>`.
    pub fn cache_dir(&self) -> Option<PathBuf> {
        self.base("XDG_CACHE_HOME", ".cache")
    }

    /// `cache_dir()` with the temp-dir fallback folded in - a cache
    /// always lands somewhere, worst case `$TMPDIR/<app>`.
    pub fn cache_dir_or_default(&self) -> PathBuf {
        self.cache_dir().unwrap_or_else(|| std::env::temp_dir().join(self.app.as_str()))
    }

    /// `$XDG_RUNTIME_DIR/<app>` - guaranteed by systemd user sessions;
    /// `None` outside one (no fallback, the directory is session-scoped).
    pub fn runtime_dir(&self) -> Option<PathBuf> {
        std::env::var_os("XDG_RUNTIME_DIR").map(|dir| PathBuf::from(dir).join(self.app.as_str()))
    }

    /// `config_dir().join(file)` - e.g. `daemon.toml`.
    pub fn config_file(&self, file: &str) -> Option<PathBuf> {
        self.config_dir().map(|dir| dir.join(file))
    }

    /// `data_dir().join(file)`.
    pub fn data_file(&self, file: &str) -> Option<PathBuf> {
        self.data_dir().map(|dir| dir.join(file))
    }

    /// `state_dir().join(file)`.
    pub fn state_file(&self, file: &str) -> Option<PathBuf> {
        self.state_dir().map(|dir| dir.join(file))
    }

    /// `cache_dir().join(file)`.
    pub fn cache_file(&self, file: &str) -> Option<PathBuf> {
        self.cache_dir().map(|dir| dir.join(file))
    }

    /// `runtime_dir().join(file)` - e.g. `auth.token`.
    pub fn runtime_file(&self, file: &str) -> Option<PathBuf> {
        self.runtime_dir().map(|dir| dir.join(file))
    }

    /// `XDG_PICTURES_DIR/<app>` from the xdg-user-dirs spec
    /// (`~/.config/user-dirs.dirs`) - where F12 screenshots and image
    /// exports land. `None` when the platform reports no pictures
    /// directory; `config_dir()` is the usual caller fallback.
    #[cfg(feature = "glib")]
    pub fn pictures_dir(&self) -> Option<PathBuf> {
        glib::user_special_dir(glib::UserDirectory::Pictures).map(|dir| dir.join(self.app.as_str()))
    }

    /// `pictures_dir()` with the degradation chain folded in:
    /// `~/Pictures/<app>` on desktops, `config_dir()` where the
    /// platform reports no pictures dir, `$TMPDIR/<app>` as the last
    /// resort. The canonical "where user-visible files land" answer -
    /// callers that want to distinguish the cases use `pictures_dir()`.
    #[cfg(feature = "glib")]
    pub fn pictures_dir_or_default(&self) -> PathBuf {
        self.pictures_dir()
            .or_else(|| self.config_dir())
            .unwrap_or_else(|| std::env::temp_dir().join(self.app.as_str()))
    }

    /// `$XDG_CONFIG_HOME`, falling back to `~/.config` - the root shared
    /// by all apps, e.g. for `systemd/user` unit files.
    pub fn config_root() -> Option<PathBuf> {
        Self::resolve("XDG_CONFIG_HOME", ".config")
    }

    /// Resolves `$var` or `$HOME/<fallback>` and appends the app segment.
    fn base(&self, var: &str, fallback: &str) -> Option<PathBuf> {
        Self::resolve(var, fallback).map(|base| base.join(self.app.as_str()))
    }

    /// Resolves `$var` or `$HOME/<fallback>` without an app segment.
    fn resolve(var: &str, fallback: &str) -> Option<PathBuf> {
        std::env::var_os(var)
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(fallback)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_app_segment_and_file() {
        let dirs = AppDirs::new("process-manager");
        if let Some(path) = dirs.runtime_file("auth.token") {
            assert!(path.ends_with("process-manager/auth.token"));
        }
        if let Some(path) = dirs.config_file("daemon.toml") {
            assert!(path.ends_with("process-manager/daemon.toml"));
        }
    }
}

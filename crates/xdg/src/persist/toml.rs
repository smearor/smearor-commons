//! TOML persistence - `toml` pretty files.

use serde::Serialize;
use serde::de::DeserializeOwned;
use std::path::Path;
use tracing::warn;

/// Loads `T` from `path` - `Default` on a missing, unreadable or
/// corrupt file. Corrupt files warn, a missing file stays silent.
pub fn load_toml<T: DeserializeOwned + Default>(path: &Path) -> T {
    try_load_toml(path).unwrap_or_default()
}

/// Loads `T` from `path` - `None` on a missing, unreadable or
/// corrupt file. Corrupt files warn.
pub fn try_load_toml<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let text = std::fs::read_to_string(path).ok()?;
    match toml::from_str(&text) {
        Ok(value) => Some(value),
        Err(error) => {
            warn!(%error, path = %path.display(), "TOML file corrupt");
            None
        }
    }
}

/// Writes `value` as pretty TOML to `path`, creating the parent
/// dir - failures only log, a read-only config dir must not take
/// the session down.
pub fn save_toml<T: Serialize>(path: &Path, value: &T) {
    if let Err(error) = try_save_toml(path, value) {
        warn!(%error, path = %path.display(), "TOML file could not be saved");
    }
}

/// Writes `value` as pretty TOML to `path`, creating the parent
/// dir - the caller picks the failure handling.
pub fn try_save_toml<T: Serialize>(path: &Path, value: &T) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let text = toml::to_string_pretty(value).map_err(std::io::Error::other)?;
    std::fs::write(path, text)
}

//! JSON persistence - `serde_json` pretty files.

use serde::Serialize;
use serde::de::DeserializeOwned;
use std::path::Path;
use tracing::warn;

/// Loads `T` from `path` - `Default` on a missing, unreadable or
/// corrupt file. Corrupt files warn, a missing file stays silent.
pub fn load_json<T: DeserializeOwned + Default>(path: &Path) -> T {
    try_load_json(path).unwrap_or_default()
}

/// Loads `T` from `path` - `None` on a missing, unreadable or
/// corrupt file. Corrupt files warn.
pub fn try_load_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let text = std::fs::read_to_string(path).ok()?;
    match serde_json::from_str(&text) {
        Ok(value) => Some(value),
        Err(error) => {
            warn!(%error, path = %path.display(), "JSON file corrupt");
            None
        }
    }
}

/// Writes `value` as pretty JSON to `path`, creating the parent
/// dir - failures only log, a read-only config dir must not take
/// the session down.
pub fn save_json<T: Serialize>(path: &Path, value: &T) {
    if let Err(error) = try_save_json(path, value) {
        warn!(%error, path = %path.display(), "JSON file could not be saved");
    }
}

/// Writes `value` as pretty JSON to `path`, creating the parent
/// dir - the caller picks the failure handling.
pub fn try_save_json<T: Serialize>(path: &Path, value: &T) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let json = serde_json::to_string_pretty(value).map_err(std::io::Error::other)?;
    std::fs::write(path, json)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
    struct Probe {
        value: u32,
    }

    #[test]
    fn save_then_load_round_trips() {
        let path = std::env::temp_dir().join(format!("commons-xdg-persist-{}.json", std::process::id()));
        save_json(&path, &Probe { value: 42 });
        assert_eq!(load_json::<Probe>(&path), Probe { value: 42 });
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn load_defaults_on_missing_and_corrupt() {
        let dir = std::env::temp_dir().join(format!("commons-xdg-persist-missing-{}", std::process::id()));
        assert_eq!(load_json::<Probe>(&dir.join("absent.json")), Probe::default());
        let corrupt = dir.join("corrupt.json");
        std::fs::create_dir_all(&dir).expect("temp dir");
        std::fs::write(&corrupt, "{not json").expect("write");
        assert_eq!(load_json::<Probe>(&corrupt), Probe::default());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

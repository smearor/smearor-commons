//! XDG base-directory resolution for Smearor applications and daemons.
//!
//! [`AppDirs`] resolves an app's conventional directories -
//! `config_dir`, `data_dir`, `state_dir`, `cache_dir`, `runtime_dir` -
//! from the XDG environment variables with `~/.config`-style fallbacks,
//! keyed by an [`AppName`] newtype.
//!
//! The `persist` module adds the settings-file contract on top:
//! soft-fail JSON ([`load_json`]/[`save_json`], feature `serde_json`)
//! and TOML ([`load_toml`]/[`save_toml`], feature `toml`) at
//! `AppDirs`-resolved paths, plus `try_*` variants for
//! `Option`/`io::Result` contracts.

mod app_dirs;
mod app_name;
#[cfg(any(feature = "serde_json", feature = "toml"))]
mod persist;

pub use app_dirs::AppDirs;
pub use app_name::AppName;
#[cfg(feature = "serde_json")]
pub use persist::load_json;
#[cfg(feature = "toml")]
pub use persist::load_toml;
#[cfg(feature = "serde_json")]
pub use persist::save_json;
#[cfg(feature = "toml")]
pub use persist::save_toml;
#[cfg(feature = "serde_json")]
pub use persist::try_load_json;
#[cfg(feature = "toml")]
pub use persist::try_load_toml;
#[cfg(feature = "serde_json")]
pub use persist::try_save_json;
#[cfg(feature = "toml")]
pub use persist::try_save_toml;

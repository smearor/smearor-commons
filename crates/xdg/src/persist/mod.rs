//! Persisted-file plumbing - load and save `serde` payloads at
//! XDG-resolved paths.
//!
//! [`load_json`]/[`save_json`] (feature `serde_json`) and
//! [`load_toml`]/[`save_toml`] (feature `toml`) implement the
//! settings-file contract every app shares: soft-fail to
//! `Default` on load, create the parent dir and pretty-write on
//! save, warn instead of failing throughout. `try_load_*` and
//! `try_save_*` expose the same mechanics for consumers that need
//! `Option`/`io::Result` contracts.

#[cfg(feature = "serde_json")]
mod json;
#[cfg(feature = "toml")]
mod toml;

#[cfg(feature = "serde_json")]
pub use json::load_json;
#[cfg(feature = "serde_json")]
pub use json::save_json;
#[cfg(feature = "serde_json")]
pub use json::try_load_json;
#[cfg(feature = "serde_json")]
pub use json::try_save_json;
#[cfg(feature = "toml")]
pub use toml::load_toml;
#[cfg(feature = "toml")]
pub use toml::save_toml;
#[cfg(feature = "toml")]
pub use toml::try_load_toml;
#[cfg(feature = "toml")]
pub use toml::try_save_toml;

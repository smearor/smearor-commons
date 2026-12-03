//! XDG base-directory resolution for Smearor applications and daemons.
//!
//! [`AppDirs`] resolves an app's conventional directories -
//! `config_dir`, `data_dir`, `state_dir`, `cache_dir`, `runtime_dir` -
//! from the XDG environment variables with `~/.config`-style fallbacks,
//! keyed by an [`AppName`] newtype.

mod app_dirs;
mod app_name;

pub use app_dirs::AppDirs;
pub use app_name::AppName;

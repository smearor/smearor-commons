use std::io::Error as IoError;
use std::path::PathBuf;
use thiserror::Error;

/// Errors from the shared daemon building blocks.
#[derive(Debug, Error)]
pub enum DaemonError {
    /// Generating an auth token from `/dev/urandom` failed.
    #[error("failed to generate auth token: {source}")]
    TokenGenerate {
        /// The underlying I/O error.
        source: IoError,
    },

    /// Reading an auth token file failed.
    #[error("failed to read auth token at {}: {source}", path.display())]
    TokenRead {
        /// The token file path.
        path: PathBuf,
        /// The underlying I/O error.
        source: IoError,
    },

    /// Writing an auth token file failed.
    #[error("failed to write auth token at {}: {source}", path.display())]
    TokenWrite {
        /// The token file path.
        path: PathBuf,
        /// The underlying I/O error.
        source: IoError,
    },

    /// The XDG config directory could not be resolved - a unit file
    /// cannot be placed.
    #[error("XDG config directory unavailable")]
    NoConfigDir,

    /// Resolving the running executable for `ExecStart` failed.
    #[error("failed to resolve current executable: {source}")]
    CurrentExe {
        /// The underlying I/O error.
        source: IoError,
    },

    /// Writing the systemd unit file failed.
    #[error("failed to write unit file at {}: {source}", path.display())]
    UnitWrite {
        /// The unit file path.
        path: PathBuf,
        /// The underlying I/O error.
        source: IoError,
    },

    /// Spawning `systemctl --user` failed - not on PATH or not a
    /// systemd session.
    #[error("failed to run systemctl --user {args}: {source}")]
    SystemctlSpawn {
        /// The arguments passed after `--user`.
        args: String,
        /// The underlying I/O error.
        source: IoError,
    },

    /// A `systemctl --user` invocation exited non-zero.
    #[error("systemctl --user {args} failed: {stderr}")]
    Systemctl {
        /// The arguments passed after `--user`.
        args: String,
        /// The captured stderr.
        stderr: String,
    },

    /// Initializing the `tracing` subscriber failed - usually because a
    /// global subscriber is already set.
    #[cfg(feature = "tracing-subscriber")]
    #[error("failed to initialize tracing: {0}")]
    TracingInit(#[source] Box<dyn std::error::Error + Send + Sync>),
}

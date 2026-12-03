//! Shared building blocks for Smearor daemons.
//!
//! - [`AuthToken`]: ephemeral bearer token written to the app's XDG
//!   runtime directory, authenticating clients of the daemon's HTTP
//!   interfaces (GraphQL, MCP).
//! - [`init_tracing`] (`tracing-subscriber` feature): env-filter
//!   subscriber init — flag, `RUST_LOG`, or `info`.
//! - [`wait_for_shutdown_signal`] (`tokio` feature): `SIGTERM`/`SIGINT`
//!   for graceful shutdown.

mod auth_token;
mod error;
#[cfg(feature = "tokio")]
mod shutdown;
#[cfg(feature = "tracing-subscriber")]
mod tracing_init;

pub use auth_token::AuthToken;
pub use auth_token::TOKEN_BYTES;
pub use auth_token::TOKEN_FILE_NAME;
pub use error::DaemonError;
#[cfg(feature = "tokio")]
pub use shutdown::wait_for_shutdown_signal;
#[cfg(feature = "tracing-subscriber")]
pub use tracing_init::init_tracing;

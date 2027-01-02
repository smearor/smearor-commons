//! Shared building blocks for Smearor daemons.
//!
//! - [`RuntimeHub`]/[`RuntimeHandle`] (`tokio` feature): the generic
//!   engine-hub pattern — `broadcast` domain events, `watch` snapshots
//!   and `mpsc` control commands, plus [`CommandEnvelope`] replies and
//!   confirmed-dispatch semantics.
//! - [`AuthToken`]: ephemeral bearer token written to the app's XDG
//!   runtime directory, authenticating clients of the daemon's HTTP
//!   interfaces (GraphQL, MCP).
//! - [`InterfaceAuth`]/[`RemoteMutationPolicy`]: the bearer check
//!   plus the `Off`/`Token`/`Allowlist` mutation-policy vocabulary
//!   those interfaces share. Clients resolve the credential through
//!   [`ClientToken`]; `bearer_auth` (`axum` feature) is the shared
//!   route middleware.
//! - [`init_tracing`]/[`init_tracing_to`] (`tracing-subscriber` feature): env-filter
//!   subscriber init — flag, `RUST_LOG`, or `info`.
//! - [`wait_for_shutdown_signal`]/[`wait_for_shutdown_and_stopping`]
//!   (`tokio` feature): `SIGTERM`/`SIGINT` for graceful shutdown.
//! - [`glib_forward`] (`glib` feature): debounced `notify`-to-D-Bus
//!   forwarding for GIO contract servers — [`glib_forward::GlibContract`]
//!   binds a daemon's property enum to its interface,
//!   [`glib_forward::ForwardState`] accumulates `notify` changes into a
//!   settled `PropertiesChanged` plus contract-specific signals.

mod auth_token;
#[cfg(feature = "axum")]
mod bearer_auth;
mod bus_name;
mod client_token;
#[cfg(feature = "tokio")]
mod command_envelope;
#[cfg(feature = "tokio")]
mod confirmed;
mod daemon_interface;
mod daemon_snapshot;
mod daemon_snapshot_revision;
#[cfg(feature = "tokio")]
mod dispatch_error;
mod error;
#[cfg(all(feature = "tokio", feature = "zbus"))]
mod event_sink;
#[cfg(all(feature = "tokio", feature = "zbus"))]
mod forward_event;
#[cfg(feature = "glib")]
pub mod glib_forward;
#[cfg(feature = "async-graphql")]
mod graphql_error;
mod interface_auth;
mod invalid_bus_name;
mod policy_error;
mod remote_mutation_policy;
#[cfg(feature = "tokio")]
mod reply;
#[cfg(feature = "tokio")]
mod runtime_handle;
#[cfg(feature = "tokio")]
mod runtime_hub;
#[cfg(feature = "tokio")]
mod runtime_loop;
pub mod sd_notify;
mod security_config;
mod service;
#[cfg(feature = "tokio")]
mod shutdown;
#[cfg(feature = "tokio")]
mod shutdown_flag;
#[cfg(all(feature = "tokio", feature = "zbus"))]
mod snapshot_diff;
#[cfg(feature = "tokio")]
mod spawn_interface;
#[cfg(feature = "tracing-subscriber")]
mod tracing_init;

pub use auth_token::AuthToken;
pub use auth_token::TOKEN_BYTES;
pub use auth_token::TOKEN_FILE_NAME;
#[cfg(feature = "axum")]
pub use bearer_auth::bearer_auth;
pub use bus_name::BusName;
pub use client_token::ClientToken;
#[cfg(feature = "tokio")]
pub use command_envelope::CommandEnvelope;
#[cfg(feature = "tokio")]
pub use confirmed::Confirmed;
pub use daemon_interface::DaemonInterface;
pub use daemon_snapshot::DaemonSnapshot;
pub use daemon_snapshot_revision::DaemonSnapshotRevision;
#[cfg(feature = "tokio")]
pub use dispatch_error::DispatchError;
pub use error::DaemonError;
#[cfg(all(feature = "tokio", feature = "zbus"))]
pub use event_sink::EventSink;
#[cfg(feature = "async-graphql")]
pub use graphql_error::GraphqlError;
#[cfg(feature = "async-graphql")]
pub use graphql_error::graphql_error;
pub use interface_auth::InterfaceAuth;
pub use invalid_bus_name::InvalidBusName;
pub use policy_error::PolicyError;
pub use remote_mutation_policy::RemoteMutationPolicy;
#[cfg(feature = "tokio")]
pub use reply::Reply;
#[cfg(feature = "tokio")]
pub use reply::ReplyReceiver;
#[cfg(feature = "tokio")]
pub use runtime_handle::CONFIRM_TIMEOUT;
#[cfg(feature = "tokio")]
pub use runtime_handle::RuntimeHandle;
#[cfg(feature = "tokio")]
pub use runtime_hub::DEFAULT_COMMAND_CHANNEL_CAPACITY;
#[cfg(feature = "tokio")]
pub use runtime_hub::DEFAULT_EVENT_CHANNEL_CAPACITY;
#[cfg(feature = "tokio")]
pub use runtime_hub::RuntimeHub;
#[cfg(feature = "tokio")]
pub use runtime_loop::RuntimeLoop;
pub use security_config::SecurityConfig;
pub use service::RestartPolicy;
pub use service::ServiceUnit;
#[cfg(feature = "tokio")]
pub use shutdown::spawn_shutdown_exit;
#[cfg(feature = "tokio")]
pub use shutdown::wait_for_shutdown_and_stopping;
#[cfg(feature = "tokio")]
pub use shutdown::wait_for_shutdown_signal;
#[cfg(feature = "tokio")]
pub use shutdown_flag::ShutdownFlag;
#[cfg(all(feature = "tokio", feature = "zbus"))]
pub use snapshot_diff::SnapshotDiff;
#[cfg(feature = "tokio")]
pub use spawn_interface::spawn_interface;
#[cfg(feature = "tracing-subscriber")]
pub use tracing_init::init_tracing;
#[cfg(feature = "tracing-subscriber")]
pub use tracing_init::init_tracing_to;

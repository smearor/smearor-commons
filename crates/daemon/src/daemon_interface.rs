//! `DaemonInterface` - the uniform serve contract the daemon-facing
//! transports (D-Bus, GraphQL, MCP) implement: each binds a runtime
//! handle plus its transport configuration, then serves until the
//! transport stops.

use std::fmt::Display;
use std::future::Future;

/// A transport-facing daemon interface. Implementors carry the
/// runtime handle and their transport's configuration; `serve` runs
/// the transport until it stops.
pub trait DaemonInterface: Send + 'static {
    /// Lifecycle log label ("D-Bus", "GraphQL", "MCP") - used by
    /// [`crate::spawn_interface`] in the failure `warn!`.
    fn name(&self) -> &'static str;

    /// The transport's error type; only its `Display` is needed for
    /// the failure log.
    type Error: Display;

    /// Serves until the transport stops. An `Err` return means the
    /// interface is gone - per daemon policy that is logged, not
    /// fatal: the engine keeps running on the remaining interfaces.
    fn serve(self) -> impl Future<Output = Result<(), Self::Error>> + Send;
}

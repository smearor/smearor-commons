//! `RemoteMutationPolicy` - how much a daemon's HTTP interfaces
//! (GraphQL, MCP streamable HTTP) may mutate state.
//!
//! Read from `security.remote_mutation` in the daemon config; D-Bus
//! is unaffected (session-bus scoped). Daemons without a policy
//! leave [`InterfaceAuth::remote_mutation`](crate::InterfaceAuth::remote_mutation)
//! at `None` - permissive by default.

use serde::Deserialize;
use serde::Serialize;

/// Mutation policy for a daemon's HTTP interfaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RemoteMutationPolicy {
    /// HTTP interfaces are read-only - mutations are served only via
    /// D-Bus.
    Off,

    /// Mutations require the bearer token from the daemon's
    /// `$XDG_RUNTIME_DIR` auth file.
    #[default]
    Token,

    /// Mutations require the bearer token and the strongest
    /// operations are additionally restricted to allow-listed
    /// commands (`security.allowed_commands`).
    Allowlist,
}

impl RemoteMutationPolicy {
    /// `Off` rejects every mutation; `Token`/`Allowlist` let the
    /// interface's own checks decide.
    pub fn permits_mutation(&self) -> bool {
        !matches!(self, Self::Off)
    }
}

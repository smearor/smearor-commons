//! `PolicyError` - rejection of a mutation under
//! [`RemoteMutationPolicy`](crate::RemoteMutationPolicy).
//!
//! Interface crates map this onto their transport's error shape
//! (GraphQL `extensions.code`, MCP `ErrorData`); the policy itself is
//! transport-agnostic.

use thiserror::Error;

/// Rejection returned by [`InterfaceAuth::check_mutation`] and
/// [`InterfaceAuth::check_command_allowed`](crate::InterfaceAuth).
#[derive(Debug, Error)]
pub enum PolicyError {
    /// `security.remote_mutation = "off"` - the HTTP interfaces are
    /// read-only; mutations are served only via D-Bus.
    #[error("mutations are disabled (security.remote_mutation = \"off\")")]
    MutationsDisabled,

    /// Under `Allowlist`, mutations accept only commands declared in
    /// `security.allowed_commands`.
    #[error("command '{0}' is not in security.allowed_commands")]
    CommandNotAllowed(String),
}

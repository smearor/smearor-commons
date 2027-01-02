//! `GraphqlError` - the interface-level failure modes every daemon's
//! GraphQL endpoint shares: bearer authentication and mutation
//! policy rejections.
//!
//! Every variant carries a machine-readable `extensions.code` into
//! the GraphQL response (Apollo convention) so clients switch on the
//! kind instead of parsing message text. Daemons with domain
//! failures keep their own richer error enum and reuse
//! [`graphql_error`] for the `extensions.code` tail - the blanket
//! `From<T: Display>` on `async_graphql::Error` would silently drop
//! the code extension.

use crate::PolicyError;
use async_graphql::Error;
use async_graphql::ErrorExtensions;
use std::fmt::Display;

/// `extensions.code` of [`PolicyError`]-driven rejections.
pub const FORBIDDEN: &str = "FORBIDDEN";

/// `extensions.code` of authentication rejections.
pub const UNAUTHENTICATED: &str = "UNAUTHENTICATED";

/// Lifts a displayable failure into an `async_graphql::Error`
/// carrying `code` in `extensions` - the shared tail of every
/// GraphQL error type, domain enums included.
pub fn graphql_error(code: &'static str, display: impl Display) -> Error {
    Error::new(display.to_string()).extend_with(move |_, extensions| extensions.set("code", code))
}

/// Failure modes of the GraphQL interface's security layer.
#[derive(Debug, thiserror::Error)]
pub enum GraphqlError {
    /// The `connection_init` payload missed or carried a wrong
    /// `authToken`.
    #[error("unauthorized: missing or invalid authToken in connection_init payload")]
    Unauthorized,

    /// `security.remote_mutation = "off"` rejects every mutation;
    /// queries keep working.
    #[error("mutations are disabled (security.remote_mutation = \"off\")")]
    MutationsDisabled,

    /// `security.allowed_commands` denied the command under
    /// `remote_mutation = "allowlist"`.
    #[error("command '{0}' is not in security.allowed_commands")]
    CommandNotAllowed(String),
}

impl GraphqlError {
    /// The `extensions.code` clients see in the GraphQL response.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unauthorized => UNAUTHENTICATED,
            Self::MutationsDisabled | Self::CommandNotAllowed(_) => FORBIDDEN,
        }
    }

    /// Lifts the typed failure into a GraphQL error carrying `code`
    /// in `extensions`.
    ///
    /// Deliberately a method rather than `From`: `async_graphql::Error`
    /// has a blanket `From<T: Display>` impl that would conflict - and
    /// silently drop the `code` extension for anything converting
    /// through it.
    pub fn into_error(self) -> Error {
        graphql_error(self.code(), self)
    }
}

impl From<PolicyError> for GraphqlError {
    fn from(error: PolicyError) -> Self {
        match error {
            PolicyError::MutationsDisabled => Self::MutationsDisabled,
            PolicyError::CommandNotAllowed(command) => Self::CommandNotAllowed(command),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::GraphqlError;
    use crate::PolicyError;

    #[test]
    fn policy_errors_map_to_forbidden() {
        let error: GraphqlError = PolicyError::MutationsDisabled.into();
        assert_eq!(error.code(), "FORBIDDEN");
        let error: GraphqlError = PolicyError::CommandNotAllowed("rm".into()).into();
        assert_eq!(error.code(), "FORBIDDEN");
    }

    #[test]
    fn into_error_carries_the_code_extension() {
        let error = GraphqlError::Unauthorized.into_error();
        let code = error.extensions.as_ref().and_then(|ext| ext.get("code"));
        assert_eq!(code, Some(&"UNAUTHENTICATED".into()));
    }
}

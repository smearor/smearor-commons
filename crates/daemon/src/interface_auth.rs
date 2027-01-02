//! `InterfaceAuth` - authentication and mutation policy shared by a
//! daemon's HTTP interfaces (GraphQL, MCP streamable HTTP).
//!
//! `token == None` means authentication is disabled - every request
//! passes; the bind address remains the only boundary. With a token,
//! requests must present it as `Authorization: Bearer <token>`
//! (plain HTTP) or an equivalent transport payload (WS
//! `connection_init`).
//!
//! `remote_mutation == None` means the daemon implements no
//! mutation policy - permissive by default, like `Some(Token)` for
//! callers. `allowed_commands` is only consulted under
//! `Some(Allowlist)`; unused daemons leave it empty.
//!
//! The D-Bus interface does not use this type - the session bus is
//! already the trust boundary.

use crate::AuthToken;
use crate::DaemonError;
use crate::PolicyError;
use crate::RemoteMutationPolicy;
use crate::SecurityConfig;
use smearor_commons_xdg::AppDirs;
use std::collections::HashSet;

/// Authentication and mutation policy for the HTTP interfaces.
#[derive(Clone, Debug, Default)]
pub struct InterfaceAuth {
    /// The ephemeral session token clients must present; `None`
    /// disables authentication.
    pub token: Option<AuthToken>,
    /// The mutation policy; `None` means the daemon has none -
    /// permissive by default.
    pub remote_mutation: Option<RemoteMutationPolicy>,
    /// Commands permitted under
    /// [`RemoteMutationPolicy::Allowlist`]; empty everywhere else.
    pub allowed_commands: HashSet<String>,
}

impl InterfaceAuth {
    /// Fully permissive - no token, no policy; the state of a
    /// daemon that has not adopted interface security yet.
    pub fn open() -> Self {
        Self::default()
    }

    /// Issues a session token (see [`AuthToken::issue`]) and returns
    /// the auth configured by `security` - the common startup path
    /// for daemons adopting the `[security]` config convention.
    pub fn issue(dirs: &AppDirs, security: &SecurityConfig) -> Result<Self, DaemonError> {
        Self::issue_with(dirs, security.remote_mutation, security.allowed_commands.clone())
    }

    /// [`issue`](Self::issue) for daemons whose own security config
    /// is a superset (extra fields like an `auth.enabled` toggle) -
    /// they pass the two policy parts directly.
    pub fn issue_with(dirs: &AppDirs, remote_mutation: RemoteMutationPolicy, allowed_commands: HashSet<String>) -> Result<Self, DaemonError> {
        Ok(Self {
            token: Some(AuthToken::issue(dirs)?),
            remote_mutation: Some(remote_mutation),
            allowed_commands,
        })
    }

    /// Token-gated without a mutation policy - the common
    /// "authenticated but otherwise unrestricted" state.
    pub fn bearer(token: AuthToken) -> Self {
        Self {
            token: Some(token),
            ..Self::default()
        }
    }

    /// Whether an `Authorization` header value carries
    /// `Bearer <token>` matching the session token. Open access
    /// when no token was configured.
    pub fn accepts_bearer(&self, authorization: Option<&str>) -> bool {
        let Some(token) = &self.token else {
            return true;
        };
        authorization
            .and_then(|value| value.strip_prefix("Bearer "))
            .is_some_and(|given| given == token.as_str())
    }

    /// Whether a raw token value matches the session token - for
    /// transports that carry the credential outside an HTTP header
    /// (e.g. the WS `connection_init` `authToken` field).
    pub fn accepts_token(&self, token: Option<&str>) -> bool {
        let Some(expected) = &self.token else {
            return true;
        };
        token.is_some_and(|given| given == expected.as_str())
    }

    /// Whether mutations may be served at all: `Some(Off)` rejects
    /// every one; `None` and the other policies let the interface's
    /// own checks decide.
    pub fn permits_mutation(&self) -> bool {
        self.remote_mutation.is_none_or(|policy| policy.permits_mutation())
    }

    /// Whether `command` is allow-listed: `Some(Allowlist)` rejects
    /// every command absent from [`Self::allowed_commands`]; every
    /// other state permits it.
    pub fn permits_command(&self, command: &str) -> bool {
        self.remote_mutation != Some(RemoteMutationPolicy::Allowlist) || self.allowed_commands.contains(command)
    }

    /// Rejects every mutation when `security.remote_mutation = "off"`.
    pub fn check_mutation(&self) -> Result<(), PolicyError> {
        if !self.permits_mutation() {
            return Err(PolicyError::MutationsDisabled);
        }
        Ok(())
    }

    /// Under `Allowlist`, accepts only commands declared in
    /// `security.allowed_commands`.
    pub fn check_command_allowed(&self, command: &str) -> Result<(), PolicyError> {
        if !self.permits_command(command) {
            return Err(PolicyError::CommandNotAllowed(command.to_string()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token_auth() -> InterfaceAuth {
        InterfaceAuth::bearer(AuthToken::generate().expect("token"))
    }

    #[test]
    fn bearer_acceptance() {
        let auth = token_auth();
        let token = auth.token.as_ref().expect("token").as_str().to_string();
        assert!(!auth.accepts_bearer(None));
        assert!(!auth.accepts_bearer(Some("Bearer wrong")));
        assert!(auth.accepts_bearer(Some(&format!("Bearer {token}"))));
        assert!(auth.accepts_token(Some(&token)));
        assert!(!auth.accepts_token(Some("other")));
    }

    #[test]
    fn open_auth_accepts_everything() {
        let auth = InterfaceAuth::open();
        assert!(auth.accepts_bearer(None));
        assert!(auth.accepts_bearer(Some("Bearer anything")));
        assert!(auth.accepts_token(None));
        assert!(auth.permits_mutation());
        assert!(auth.permits_command("anything"));
    }

    #[test]
    fn off_rejects_mutations() {
        let auth = InterfaceAuth {
            remote_mutation: Some(RemoteMutationPolicy::Off),
            ..token_auth()
        };
        assert!(!auth.permits_mutation());
        assert!(matches!(auth.check_mutation(), Err(PolicyError::MutationsDisabled)));
        assert!(auth.check_command_allowed("anything").is_ok());
        // Auth itself still applies - reads stay reachable.
        assert!(!auth.accepts_bearer(None));
    }

    #[test]
    fn allowlist_gates_commands() {
        let auth = InterfaceAuth {
            remote_mutation: Some(RemoteMutationPolicy::Allowlist),
            allowed_commands: HashSet::from(["firefox".to_string()]),
            ..token_auth()
        };
        assert!(auth.permits_mutation());
        assert!(auth.permits_command("firefox"));
        assert!(!auth.permits_command("rm"));
        assert!(matches!(
            auth.check_command_allowed("rm"),
            Err(PolicyError::CommandNotAllowed(command)) if command == "rm"
        ));
        // Without Allowlist the set is inert.
        let auth = InterfaceAuth {
            remote_mutation: Some(RemoteMutationPolicy::Token),
            ..auth.clone()
        };
        assert!(auth.permits_command("rm"));
    }
}

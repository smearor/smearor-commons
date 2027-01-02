//! `ClientToken` - the client side of the daemon's bearer
//! authentication: resolves the token the [`crate::InterfaceAuth`]
//! checks against.
//!
//! Resolution order for [`ClientToken::resolve`]: an explicit value
//! (flag/env) wins, else the configured value (e.g. `client.toml`'s
//! `token`), else the `auth.token` file the daemon writes via
//! [`AuthToken::write`](crate::AuthToken) to `$XDG_RUNTIME_DIR/<app>/`.
//! `None` means the client talks unauthenticated.

use crate::AuthToken;
use smearor_commons_xdg::AppDirs;
use std::fmt::Debug;
use std::fmt::Display;
use std::fmt::Formatter;

/// Bearer token for a daemon's HTTP interfaces.
#[derive(Clone, PartialEq, Eq)]
pub struct ClientToken(String);

impl ClientToken {
    /// Wraps a raw token value.
    pub fn new(token: impl Into<String>) -> Self {
        Self(token.into())
    }

    /// Resolves the effective token for `dirs`: `explicit` wins, then
    /// `configured`, then the daemon's token file. `None` when no
    /// source yields one.
    pub fn resolve(dirs: &AppDirs, explicit: Option<String>, configured: Option<String>) -> Option<Self> {
        explicit.or(configured).map(Self::new).or_else(|| Self::from_token_file(dirs))
    }

    /// Reads the `auth.token` file the daemon generated on startup
    /// (mode `0600`, tmpfs-backed).
    fn from_token_file(dirs: &AppDirs) -> Option<Self> {
        let path = AuthToken::path(dirs)?;
        let token = std::fs::read_to_string(path).ok()?;
        Some(Self(token.trim().to_owned()))
    }

    /// The raw token value - the `Authorization: Bearer` header and
    /// the WS `connection_init` `authToken` payload.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Redacted - tokens must not leak into logs.
impl Display for ClientToken {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("<redacted>")
    }
}

/// Redacted - tokens must not leak into logs.
impl Debug for ClientToken {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(self, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_prefers_explicit_then_configured() {
        let dirs = AppDirs::new("smearor-test-nonexistent");
        let token = ClientToken::resolve(&dirs, Some("flag".to_string()), Some("file".to_string())).expect("explicit wins");
        assert_eq!(token.as_str(), "flag");
        let token = ClientToken::resolve(&dirs, None, Some("file".to_string())).expect("configured wins");
        assert_eq!(token.as_str(), "file");
    }

    #[test]
    fn resolve_falls_back_to_token_file() {
        let temp = std::env::temp_dir().join(format!("smearor-client-token-test-{}", std::process::id()));
        let dirs = AppDirs::new("smearor-test-token");
        std::fs::create_dir_all(temp.join("smearor-test-token")).expect("app dir");
        // Test-local env override - tests in this process run
        // single-threaded per crate test harness isolation.
        unsafe { std::env::set_var("XDG_RUNTIME_DIR", &temp) };
        let written = AuthToken::generate().expect("token");
        written.write(&AuthToken::path(&dirs).expect("path")).expect("write");
        let token = ClientToken::resolve(&dirs, None, None).expect("token file");
        assert_eq!(token.as_str(), written.as_str());
        unsafe { std::env::remove_var("XDG_RUNTIME_DIR") };
        let _ = std::fs::remove_dir_all(&temp);
    }

    #[test]
    fn display_is_redacted() {
        assert_eq!(ClientToken::new("secret").to_string(), "<redacted>");
        assert_eq!(format!("{:?}", ClientToken::new("secret")), "<redacted>");
    }
}

//! `SecurityConfig` - the `[security]` config section shared by
//! daemon config files (`daemon.toml`, or embedded in a daemon's own
//! `config.toml` like `tangible-objects`).
//!
//! The section is fully optional: a missing file or absent fields
//! fall back to the defaults, which keep the interfaces usable
//! (`remote_mutation = "token"`) without granting command spawning
//! (`allowed_commands` empty).
//!
//! Field names deserialize in `snake_case` canonically; kebab-case
//! spellings (`remote-mutation`) are accepted as aliases so daemons
//! embedding the section inside a `rename_all = "kebab-case"` config
//! stay compatible.

use crate::RemoteMutationPolicy;
use serde::Deserialize;
use serde::Serialize;
use std::collections::HashSet;

/// Security and authentication options (`security` section).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SecurityConfig {
    /// Mutation policy for the HTTP interfaces (`off`/`token`/
    /// `allowlist`).
    #[serde(alias = "remote-mutation")]
    pub remote_mutation: RemoteMutationPolicy,

    /// Commands permitted under [`RemoteMutationPolicy::Allowlist`] -
    /// daemons serving no command-spawning mutation leave it empty.
    #[serde(alias = "allowed-commands")]
    pub allowed_commands: HashSet<String>,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            remote_mutation: RemoteMutationPolicy::Token,
            allowed_commands: HashSet::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SecurityConfig;
    use crate::RemoteMutationPolicy;

    #[test]
    fn defaults_to_token_policy() {
        let config = SecurityConfig::default();
        assert_eq!(config.remote_mutation, RemoteMutationPolicy::Token);
        assert!(config.allowed_commands.is_empty());
    }

    #[test]
    fn absent_fields_fall_back_to_defaults() {
        let config: SecurityConfig = toml::from_str("").unwrap();
        assert_eq!(config.remote_mutation, RemoteMutationPolicy::Token);
    }

    #[test]
    fn accepts_kebab_case_aliases() {
        let config: SecurityConfig = toml::from_str("remote-mutation = \"off\"\nallowed-commands = [\"notify-send\"]").unwrap();
        assert_eq!(config.remote_mutation, RemoteMutationPolicy::Off);
        assert!(config.allowed_commands.contains("notify-send"));
    }
}

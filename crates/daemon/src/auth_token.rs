use crate::DaemonError;
use smearor_commons_xdg::AppDirs;
use std::fmt::Debug;
use std::fmt::Display;
use std::fmt::Formatter;
use std::io::Read;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use tracing::debug;
use tracing::warn;

/// Raw byte length of a generated auth token — 256 bit.
pub const TOKEN_BYTES: usize = 32;

/// Conventional file name of the token file below an app's runtime dir.
pub const TOKEN_FILE_NAME: &str = "auth.token";

/// Hex digits for token encoding.
const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

/// A bearer token authenticating clients of a daemon's HTTP interfaces.
///
/// The daemon generates it ephemerally at startup and writes it to
/// `$XDG_RUNTIME_DIR/<app>/auth.token` with mode `0600` — tmpfs-backed,
/// user-only readable, gone on logout. Clients read it via
/// [`AuthToken::read`] and send it as `Authorization: Bearer`.
///
/// `Debug` and `Display` are redacted so the secret cannot leak into
/// logs; use [`AuthToken::as_str`] only where the raw value is needed.
#[derive(Clone)]
pub struct AuthToken(String);

impl AuthToken {
    /// The conventional token path for `dirs`: `runtime_dir()/auth.token`.
    ///
    /// `None` outside a session (`XDG_RUNTIME_DIR` unset).
    pub fn path(dirs: &AppDirs) -> Option<PathBuf> {
        dirs.runtime_file(TOKEN_FILE_NAME)
    }

    /// Generates a fresh token and publishes it to
    /// `$XDG_RUNTIME_DIR/<app>/auth.token` (mode `0600`) so same-user
    /// clients can read the credential. Generation and write failures
    /// are fatal - an unshared token would lock every client out. A
    /// missing `$XDG_RUNTIME_DIR` only warns: the token still
    /// authenticates, clients just cannot read it from the file.
    pub fn issue(dirs: &AppDirs) -> Result<Self, DaemonError> {
        let token = Self::generate()?;
        match Self::path(dirs) {
            Some(path) => token.write(&path)?,
            None => warn!("$XDG_RUNTIME_DIR is not set - no auth token written; interface clients cannot read the credential"),
        }
        Ok(token)
    }

    /// Generates a fresh 256-bit token from `/dev/urandom`, hex-encoded
    /// to 64 characters.
    pub fn generate() -> Result<Self, DaemonError> {
        let mut bytes = [0u8; TOKEN_BYTES];
        std::fs::File::open("/dev/urandom")
            .and_then(|mut file| file.read_exact(&mut bytes))
            .map_err(|source| DaemonError::TokenGenerate { source })?;
        let mut token = String::with_capacity(TOKEN_BYTES * 2);
        for byte in bytes {
            token.push(HEX_DIGITS[(byte >> 4) as usize] as char);
            token.push(HEX_DIGITS[(byte & 0x0f) as usize] as char);
        }
        Ok(Self(token))
    }

    /// The raw token string — for `Authorization` headers and file
    /// writes. Never log it.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Writes the token to `path` with mode `0600`, creating parent
    /// directories as needed.
    ///
    /// The mode is set at open time for new files (no window with
    /// default-umask permissions) and enforced afterwards for
    /// pre-existing files.
    pub fn write(&self, path: &Path) -> Result<(), DaemonError> {
        let token_write = |source| DaemonError::TokenWrite {
            path: path.to_path_buf(),
            source,
        };
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(token_write)?;
        }
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(path).map_err(token_write)?;
        file.write_all(self.0.as_bytes()).map_err(token_write)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(std::fs::Permissions::from_mode(0o600)).map_err(token_write)?;
        }
        debug!(path = %path.display(), "wrote auth token");
        Ok(())
    }

    /// Reads a token file written by [`AuthToken::write`]; surrounding
    /// whitespace is trimmed.
    pub fn read(path: &Path) -> Result<Self, DaemonError> {
        let token = std::fs::read_to_string(path).map_err(|source| DaemonError::TokenRead {
            path: path.to_path_buf(),
            source,
        })?;
        Ok(Self(token.trim().to_string()))
    }
}

impl Debug for AuthToken {
    /// Redacted — the secret never appears in logs.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("AuthToken(***)")
    }
}

impl Display for AuthToken {
    /// Redacted — use [`AuthToken::as_str`] for the raw value.
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("***")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_produces_64_hex_chars() {
        let token = AuthToken::generate().expect("generate token");
        assert_eq!(token.as_str().len(), TOKEN_BYTES * 2);
        assert!(token.as_str().chars().all(|c| c.is_ascii_hexdigit()));
        let other = AuthToken::generate().expect("generate token");
        assert_ne!(token.as_str(), other.as_str());
    }

    #[test]
    fn write_read_roundtrip() {
        let dir = std::env::temp_dir().join(format!("smearor-commons-daemon-test-{}", std::process::id()));
        let path = dir.join("nested").join("auth.token");
        let token = AuthToken::generate().expect("generate token");
        token.write(&path).expect("write token");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).expect("metadata").permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        let read_back = AuthToken::read(&path).expect("read token");
        assert_eq!(read_back.as_str(), token.as_str());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn debug_and_display_are_redacted() {
        let token = AuthToken::generate().expect("generate token");
        assert_eq!(format!("{token:?}"), "AuthToken(***)");
        assert_eq!(format!("{token}"), "***");
    }
}

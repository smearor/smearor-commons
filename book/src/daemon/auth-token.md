# Auth Token

The shared secret between a daemon and its interface clients:
generated ephemerally at startup, written to the app's XDG runtime
directory, read by clients from the same location.

## Lifecycle

```rust
use smearor_commons_daemon::AuthToken;
use smearor_commons_xdg::AppDirs;

let dirs = AppDirs::new("process-manager");
if let Some(path) = AuthToken::path(&dirs) {
    let token = AuthToken::generate()?;
    token.write(&path)?;   // $XDG_RUNTIME_DIR/process-manager/auth.token, mode 0600
}

// client side:
let token = AuthToken::read(&path)?;
let header = format!("Authorization: Bearer {}", token.as_str());
```

- `AuthToken::generate()` — 256 bits from `/dev/urandom`, hex-encoded
  to 64 chars (`TOKEN_BYTES` × 2)
- `AuthToken::path(&dirs)` — `runtime_dir()/auth.token` (`TOKEN_FILE_NAME`);
  `None` outside a session
- `write` — creates parent dirs; mode `0600` at open time *and*
  enforced on pre-existing files — no window with default-umask
  permissions
- `read` — reads the file, trims whitespace

## Security properties

Ephemeral by construction: `$XDG_RUNTIME_DIR` is tmpfs, user-owned,
wiped on logout — no persistence risk. The token is **never** logged:
`Debug` and `Display` are redacted (`AuthToken(***)` / `***`); reach
for `as_str()` only where the raw value is needed — the
`Authorization` header, the file write.

It protects against *other users* and *sandboxed apps* (filesystem
boundary), not against unsandboxed same-user processes — that is what
per-interface mutation policies (`remote_mutation = off | token |
allowlist`) are for.

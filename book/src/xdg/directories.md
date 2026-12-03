# Directories

## `AppDirs` — resolution on demand

```rust
use smearor_commons_xdg::AppDirs;

let dirs = AppDirs::new("process-manager");
dirs.config_dir();    // $XDG_CONFIG_HOME/process-manager   or  ~/.config/process-manager
dirs.data_dir();      // $XDG_DATA_HOME/process-manager     or  ~/.local/share/process-manager
dirs.state_dir();     // $XDG_STATE_HOME/process-manager    or  ~/.local/state/process-manager
dirs.cache_dir();     // $XDG_CACHE_HOME/process-manager    or  ~/.cache/process-manager
dirs.runtime_dir();   // $XDG_RUNTIME_DIR/process-manager   — session-only, no fallback
```

`AppDirs` keeps just the `AppName`; each call reads the environment
fresh. `Clone` is cheap — build one at startup and hand clones to
whoever needs a path.

| Method | Env var | Fallback | Typical content |
|---|---|---|---|
| `config_dir()` | `XDG_CONFIG_HOME` | `~/.config` | `daemon.toml` and other user config |
| `data_dir()` | `XDG_DATA_HOME` | `~/.local/share` | assets, persistent data |
| `state_dir()` | `XDG_STATE_HOME` | `~/.local/state` | logs, history, restart state |
| `cache_dir()` | `XDG_CACHE_HOME` | `~/.cache` | regeneratable caches |
| `runtime_dir()` | `XDG_RUNTIME_DIR` | — | `auth.token`, sockets — tmpfs, gone on logout |

## File joiners

Each directory pairs with a `*_file` method that appends a file name:

```rust
let config = dirs.config_file("daemon.toml");
let token = dirs.runtime_file("auth.token");
```

## `AppName` — the per-app segment

```rust
use smearor_commons_xdg::AppName;

let app = AppName::new("process-manager");
app.as_str(); // "process-manager"
```

`AppName` is the single path component every directory joins —
contract: no separators, not empty. `From<&str>`/`From<String>`/`FromStr`
and `Display` make it a drop-in for CLI values and config fields;
`#[serde(transparent)]` keeps it a plain string on the wire.

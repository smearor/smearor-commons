# smearor-commons-xdg

XDG base-directory resolution for the Smearor ecosystem — pure `std`,
one `serde` dependency. Every daemon and app answers the same five
questions the same way: *where is my config, my data, my state, my
cache and my session runtime dir?* — resolved from the XDG
environment with the spec's fallbacks, keyed by an `AppName` newtype.

## What's inside

- [Directories](./xdg/directories.md) — `AppDirs`, the five base
  directories with their env vars and `~/` fallbacks, and the
  `*_file` joiners

```mermaid
flowchart LR
    app["AppName\n\"process-manager\""] --> dirs["AppDirs"]
    dirs --> cfg["config_dir()\n$XDG_CONFIG_HOME → ~/.config"]
    dirs --> dat["data_dir()\n$XDG_DATA_HOME → ~/.local/share"]
    dirs --> st["state_dir()\n$XDG_STATE_HOME → ~/.local/state"]
    dirs --> cch["cache_dir()\n$XDG_CACHE_HOME → ~/.cache"]
    dirs --> rt["runtime_dir()\n$XDG_RUNTIME_DIR — no fallback"]
```

## The pieces at a glance

| Type | Role |
|---|---|
| `AppName` | the per-app path segment — one component, e.g. `"process-manager"`; serializes transparently |
| `AppDirs` | resolves the app's five XDG directories on demand — `config_dir`, `data_dir`, `state_dir`, `cache_dir`, `runtime_dir` plus `*_file(file)` joiners |

Every method returns `Option<PathBuf>`: a base directory is `None`
when its variable is unset and no fallback applies — `runtime_dir`
outside a session, or anything without `HOME`. Resolution happens
per call, so tests and long-running processes pick up environment
changes.

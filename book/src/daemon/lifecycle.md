# Lifecycle

## `init_tracing` — logging setup

```rust
use smearor_commons_daemon::init_tracing;

init_tracing(cli.log_level.as_deref())?; // flag → RUST_LOG → "info"
```

Feature `tracing-subscriber`. Priority: the explicit `filter`
argument, then `RUST_LOG`, then `info`. Uses `try_init` — an
already-installed subscriber surfaces as
`DaemonError::TracingInit` instead of a panic (relevant for embedded
consumers sharing a process).

## `wait_for_shutdown_signal` — graceful shutdown

```rust
use smearor_commons_daemon::wait_for_shutdown_signal;

wait_for_shutdown_signal().await?;   // SIGTERM or SIGINT
// ... send Shutdown to the engine, join threads, stop children
```

Feature `tokio`. Unix: `SIGTERM` (systemd `systemctl stop`, service
managers) or `SIGINT` (Ctrl+C); other platforms: Ctrl+C. Returns
`io::Result` — signal handler registration can fail.

The daemon's shutdown flow built on it: await the signal → send the
engine's `Shutdown` command → join the runtime thread → stop managed
children → exit `0`.

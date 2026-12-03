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

## `wait_for_shutdown_and_stopping` — signal plus `STOPPING=1`

The ready-made graceful-stop future: waits for the signal, then sends
`sd_notify::stopping()` so systemd's `TimeoutStopSec` accounting
starts before the engine's final work (state flush, child stops):

```rust
use smearor_commons_daemon::wait_for_shutdown_and_stopping;

tokio::select! {
    () = engine_loop() => {}
    result = wait_for_shutdown_and_stopping() => {
        result?;  // flush, stop children, exit
    }
}
```

## `sd_notify::Watchdog` — feeding from `select!` loops

`RuntimeLoop::run` feeds the watchdog automatically. Loops that
`select!` over several branches (async engine loops) add one arm per
[`Watchdog`] feeder — armed from `$WATCHDOG_USEC`, permanently
inactive when systemd configured no `WatchdogSec`:

```rust
use smearor_commons_daemon::sd_notify::Watchdog;

let mut watchdog = Watchdog::new();
loop {
    tokio::select! {
        command = hub.commands.recv() => { /* ... */ }
        _ = watchdog.feed_when_due() => {}
    }
}
```

[`Watchdog`]: crate::sd_notify::Watchdog

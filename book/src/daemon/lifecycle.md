# Lifecycle

![Daemon lifecycle with sd_notify points](img/lifecycle.svg)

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

`init_tracing_to(writer, filter)` is the generalized form - daemons
serving a protocol on stdout (e.g. an MCP stdio server) pass
`std::io::stderr` so log lines cannot corrupt the wire:

```rust
use smearor_commons_daemon::init_tracing_to;

init_tracing_to(std::io::stderr, cli.log_level.as_deref())?;
```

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

## The other loop shapes — `PollWatchdog`, `ShutdownFlag`, `spawn_shutdown_exit`

![The three daemon loop shapes and their wiring](img/loop-shapes.svg)

`RuntimeLoop::run` covers sleep-polling loops and `Watchdog` covers
async `select!` loops; two loop shapes need their own plumbing:

- **synchronous device/fd loops** (`poll` on an evdev fd): feed
  `sd_notify::PollWatchdog::feed()` once per iteration — throttled
  to half `WATCHDOG_USEC`, free when disarmed. Signals cannot be
  awaited in these loops, so `ShutdownFlag::spawn()` runs a small
  waiter thread that flips an `AtomicBool` on `SIGTERM`/`SIGINT`
  (after sending `STOPPING=1`); the loop polls `is_set()` per turn.
- **foreign main loops** (a GUI toolkit's `main()` the process
  cannot leave): `spawn_shutdown_exit()` parks the same waiter
  thread — on the signal it reports `STOPPING=1` and calls
  `exit(0)`, upgrading the default disposition-kill to a clean
  exit status.

## `ServiceUnit` — installing the user service

Daemons install their own systemd unit: `ServiceUnit` renders the
unit text, resolves `ExecStart` from `std::env::current_exe()` at
install time (dev builds and `cargo install` both land correctly),
writes it atomically under `$XDG_CONFIG_HOME/systemd/user/` and runs
`daemon-reload` + `enable`/`enable --now` through `systemctl --user`.
`ServiceUnit::new` carries the ecosystem defaults — `Type=notify`,
30 s watchdog (fed by `RuntimeLoop`/`Watchdog`), 15 s stop budget,
`graphical-session.target` lifecycle:

```rust
use smearor_commons_daemon::ServiceUnit;

let unit = ServiceUnit::new("process-managerd", "smearor process manager daemon");
unit.install(now)?;   // write + daemon-reload + enable [--now]
unit.uninstall()?;    // disable --now + remove + daemon-reload
```

`render()` is pure — the file shape is unit-testable without I/O.
`systemctl` failures surface as `DaemonError::Systemctl` with the
captured stderr (e.g. "Failed to connect to bus" outside systemd
sessions); `uninstall` tolerates them since the unit may be gone
manager-side already. Nothing here needs `libsystemd` or `zbus` —
`systemctl` subprocess is the protocol surface.

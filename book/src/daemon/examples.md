# Reference daemons

Three runnable skeletons in `crates/daemon/examples/` — one per loop
shape, each a complete minimal daemon: stub engine, hub wiring, signal
handling, watchdog feeding, `sd_notify` points and the
`install-service` subcommand. They are the composition reference the
prose pages describe piece by piece — copy the matching one when
starting a new daemon.

![The three daemon loop shapes and their wiring](img/loop-shapes.svg)

## `poll_daemon` — the sleep-poll shape

For engines whose truth is pull-based (an OS state table, a process
registry): a worker thread runs `RuntimeLoop::run`, which drains
commands, drains engine events, publishes the snapshot and feeds the
watchdog automatically. `#[tokio::main]` awaits
`wait_for_shutdown_and_stopping` and stops the loop through the
command channel. This is `process-managerd`'s shape.

## `select_daemon` — the async `select!` shape

For engines with push-based inputs and deadlines (channels, timers,
end-signals): `#[tokio::main]` runs the loop itself — one `select!`
arm per source: `hub.commands.recv()`, the shutdown signal,
`Watchdog::feed_when_due()` and a periodic-work tick. No engine
thread, no command drain — commands apply on arrival. This is
`memod`'s/`wallpaperd`'s shape.

## `fd_poll_daemon` — the blocking fd-poll shape

For engines driven by a kernel descriptor (an evdev device, an
inotify watch): the loop blocks in `poll(fd, timeout)` and cannot
await, so `main` stays synchronous — `ShutdownFlag::spawn()` runs a
waiter thread that flips an `AtomicBool` on the signal, and
`PollWatchdog::feed()` pings once per turn. This is
`tangible-objectsd`'s shape.

```sh
cargo run -p smearor-commons-daemon --features tokio,tracing-subscriber --example poll_daemon
```

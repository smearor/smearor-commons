# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed

- `smearor-commons-daemon`: `ForwardState` kept the settle timer's `SourceId` in `pending` after it fired - the next `mark_changed` called `SourceId::remove` on the dead id, which panics inside a `notify` trampoline and aborts the process. `pending` is cleared when the timer runs, and removal goes through `g_source_remove` (non-panicking) for teardown races.
- CI: install `libgtk-4-dev`, `libgtk4-layer-shell-dev` and `libxkbcommon-dev` on runners so `--all-features` builds (gtk4, gtk4-layer-shell, cairo, smithay) find the required system libraries; removed unused workspace dependencies (`evdev`, `smearor-commons-color`, `smearor-commons-font`).

### Changed

- `smearor-commons-layout`: `Seat.side` replaced by `Seat.anchor: TableAnchor` — `Side(TableSide)` or `Corner(TableCorner)`, so corner seats are a discrete anchor instead of an edge offset near 0/1. Serde stays compatible: `anchor` reads the legacy `side` spelling and untagged `TableAnchor` keeps the `"bottom"`/`"bottom_left"` wire shape. `clockwise()`/`counter_clockwise()` step a corner seat onto the edge its corner leaves by; `SeatLayout` places corner seats verbatim on their diagonal lane.
- `smearor-commons-daemon`: `RuntimeHandle::send_command` now returns `Box<SendError<C>>` for consistency with `try_send_command` - the error carries the rejected command back, which is large for enum commands.
- `smearor-commons-{color,daemon,geometry,layout,physics}`: the `zbus` feature now pulls `zbus` 6.6 instead of the standalone `zvariant` crate — zvariant was merged into zbus (`zbus::Type`/`Signature`/`signature!`, wire helpers under `zbus::wire`), so dependent crates get a single `Type` trait identity across the ecosystem.


### Added

- `smearor-commons-daemon`: `RuntimeHandle::send_acked`/`send_acked_within` returning `Confirmed<Option<E>, S>` - the ack alone is the confirmation for engines whose commands may apply without emitting an event (the first matching event still rides along as `Option`); `RuntimeHandle` `Clone` is now implemented manually so cloning no longer requires `C: Clone` (a `CommandEnvelope` command type is not `Clone`).
- `smearor-commons-daemon`: `ShutdownFlag::spawn()` + `spawn_shutdown_exit()` (`tokio`) - the graceful-shutdown plumbing for daemons whose engine loop is a synchronous `poll` and cannot `select!` on `wait_for_shutdown_and_stopping`: a waiter thread flips a flag the loop polls per iteration, resp. exits the process (GUI main loops) after `STOPPING=1`.
- `smearor-commons-daemon`: `sd_notify::PollWatchdog` (std-only) - the synchronous-loop counterpart of `sd_notify::Watchdog`: `feed()` per loop iteration, armed from `WATCHDOG_USEC`, throttled to half the configured interval. `RuntimeLoop::run` now delegates its feeding to it.
- `smearor-commons-daemon`: three reference daemons in `examples/` — `poll_daemon` (sleep-poll via `RuntimeLoop`), `select_daemon` (async `select!` with `Watchdog` arm) and `fd_poll_daemon` (blocking fd-poll with `ShutdownFlag` + `PollWatchdog`), each a complete minimal daemon including the `install-service` subcommand; documented in the new book page "Reference Daemons" with SVG diagrams for the hub trio, the loop shapes and the sd_notify lifecycle.
- `smearor-commons-daemon`: `wait_for_shutdown_and_stopping` no longer propagates a `STOPPING=1` send failure - the signal result is `Ok` even when the notify datagram fails (logged via `warn!`).


- Initial workspace scaffold: `smearor-commons-geometry` and `smearor-commons-color` crate skeletons in a mono-workspace, prepared for publication to crates.io.
- `smearor-commons-geometry`: `Circle::bounding_box` returning the circumscribed square as `Rect<U, f64>`.
- `smearor-commons-layout`: headless, unit-generic tabletop layouting — `TableSide` (exhaustive clockwise/counter-clockwise stepping, `nearest(RotationRad)`, `anchor_weights()`), `Seat` (side plus optional edge `Fraction` offset; `perimeter_position()` orders seats along the table perimeter, `next_in`/`previous_in` find the next occupied seat in a roster, `placement()` positions a footprint in front of a seat), the `LayoutStrategy` trait with `FlowLayout` (non-overlapping anchored rows with wrapping) and `SeatLayout` (explicit seats win, `SeatAssignment::RoundRobin` distributes the rest over `TableSide::ALL`), `Placement<U>`/`LayoutItem<U>` and `LayoutError::DoesNotFit`.
`Seat::fanned_placement` places an item in the free spot nearest a
seat — filling freed gaps along the edge lane, checking `gap`
clearance against every physically occupying item, and allowing a
lane behind the edge row when the queue reaches farther from the seat
(`TableSide::right_direction`, `nearest_free_slot`).
- `smearor-commons-layout`: virtual surface types `WorkspaceSize<U>`
(`FollowWidget`/`Fixed`/`Infinite`) and `View<U>` — a camera region
with on-screen `rotation`, `pan`/`zoom_at`/`rotate_around`,
`to_widget`/`to_workspace` mapping (expand-to-fit), `physical_zoom`
for dpi-calibrated millimeters, and `Interpolate` for animated view
transitions.
- `smearor-commons-layout`: `TableAnchor` (`Side`/`Corner`) with `rotation()` (edge quarter turn vs. corner diagonal eighth turn), untagged serde and `Display`/`FromStr`; `TableCorner` (`ALL`, `clockwise`/`counter_clockwise`, `adjacent_sides`, `perimeter_position`/`from_perimeter`, `diagonal` as `EighthTurn`, `origin` in bounds); `Seat::at_corner`, `Seat::side`/`Seat::corner` accessors, `Seat::nearest_corner`, `Seat::corner_distance` and `Seat::corner_snapped` (re-anchor a near-corner seat), `SeatPose::corner_snapped_orientation`; diagonal `placement`/`fanned_placement` for corner anchors (lane along the corner bisector towards the bounds' center).
- `smearor-commons-animation`: `Interpolate` trait (scalars, `Vec2`, `RotationRad` shortest-arc, `ScaleFactor`), `Span`/`ThreePhaseSpan` trajectories, `TimedAnimation` with `EasingFunction`s, and a `gtk4`-gated `drive` helper running animations on a widget's frame clock.
- `smearor-commons-layer`: layer-shell vocabulary — `SmearorLayer`, `LayerConfig` and orientation-to-edge conversions shared by CLI args, config files and layer-shell surfaces, with an optional `gtk4-layer-shell` bridge.
- `smearor-commons-xdg`: `AppName` newtype and `AppDirs` — `config`/`data`/`state`/`cache`/`runtime` directory resolution per freedesktop spec with `~/.config`-style fallbacks and `*_file` joiners.
- `smearor-commons-xdg`: `AppDirs::config_root()` — the shared `$XDG_CONFIG_HOME`/`~/.config` root without app segment (e.g. for `systemd/user` unit files).
- `smearor-commons-daemon`: `ServiceUnit`/`RestartPolicy` — systemd user-service installer: renders the unit text (ecosystem defaults: `Type=notify`, 30 s watchdog, 15 s stop budget, `graphical-session.target` lifecycle; customizable via `notify`, `watchdog`, `exec_args`, `supplementary_groups`, `restart`), resolves `ExecStart` from `current_exe()`, writes atomically under `systemd/user/` and drives `systemctl --user daemon-reload`/`enable [--now]`/`disable --now`; new `DaemonError` variants `NoConfigDir`/`CurrentExe`/`UnitWrite`/`SystemctlSpawn`/`Systemctl`.
- `smearor-commons-daemon`: shared daemon building blocks — `AuthToken` (256-bit `/dev/urandom` token, `0600` write, redacted `Debug`/`Display`), `sd_notify` (pure-`std` READY/STOPPING/WATCHDOG/STATUS datagrams plus `watchdog_interval()`), `DaemonSnapshot<T>`/`DaemonSnapshotRevision` (state plus monotonic publication counter) and `DaemonError`; `tokio`-gated `RuntimeHub`/`RuntimeHandle<E, S, C>` (broadcast events, watch snapshot, mpsc commands, `send_confirmed`), `RuntimeLoop` template-method trait with automatic watchdog feeding, `CommandEnvelope`, `Reply`/`ReplyReceiver` aliases and `wait_for_shutdown_signal`; `tracing-subscriber`-gated `init_tracing`/`init_tracing_to` (writer override - stderr for stdout-protocol daemons).
- `smearor-commons-daemon`: `sd_notify::Watchdog` (`tokio`-gated) - a feeder for `async select!` engine loops, armed from `$WATCHDOG_USEC` at `watchdog_interval() / 2` and permanently inactive when no `WatchdogSec` is configured (`feed_when_due()` as a select arm).
- `smearor-commons-daemon`: `wait_for_shutdown_and_stopping()` (`tokio`-gated) - waits for SIGTERM/SIGINT, then sends `STOPPING=1` so `TimeoutStopSec` accounting starts before the engine's final flush.
- `smearor-commons-daemon`: `RuntimeHub::<E, DaemonSnapshot<T>, C>::new_with_state`/`with_state_capacities` - seed the watch with the initial state at `DaemonSnapshotRevision::ZERO` without constructing the wrapper by hand.
- `smearor-commons-daemon`: `async-graphql`/`schemars`/`zbus` features - the usual interface-binding trio on `DaemonSnapshotRevision` (scalar, `JsonSchema`, `zvariant::Type`).

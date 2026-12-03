use crate::RuntimeHub;
use crate::sd_notify;
use std::thread;
use std::time::Duration;
use std::time::Instant;

/// The daemon runtime's per-tick skeleton - the shared engine loop
/// behind [`RuntimeHub`].
///
/// The pattern is identical across Smearor daemons: each iteration
/// drains control commands, drains engine-side events into domain
/// events, and publishes the snapshot if it changed. Domains implement
/// the five required methods; [`pump`](RuntimeLoop::pump),
/// [`drain_commands`](RuntimeLoop::drain_commands) and
/// [`run`](RuntimeLoop::run) come for free.
///
/// Runtimes with an async loop (GUI-driven, timer-driven) implement
/// the same trait and override `run` - `pump` still fixes the step
/// order.
pub trait RuntimeLoop {
    /// The domain event type broadcast to subscribers.
    type Event: Clone;
    /// The snapshot type published on the watch channel.
    type Snapshot;
    /// The control command type drained from the command channel.
    type Command;

    /// The engine-side hub channels - events, snapshot, command queue.
    fn hub(&mut self) -> &mut RuntimeHub<Self::Event, Self::Snapshot, Self::Command>;

    /// Applies one drained control command to the engine.
    fn handle_command(&mut self, command: Self::Command);

    /// Translates pending engine-side events (reaper exits, detection
    /// results, ...) into domain events and publishes them via
    /// [`RuntimeHub::publish_event`].
    fn drain_engine_events(&mut self);

    /// Publishes the current snapshot via
    /// [`RuntimeHub::publish_snapshot`] if it changed since the last
    /// publication.
    fn publish_snapshot(&mut self);

    /// Whether the loop should exit - set by a shutdown command
    /// handled in [`handle_command`](RuntimeLoop::handle_command).
    fn is_shutdown(&self) -> bool;

    /// Drains all pending control commands through
    /// [`handle_command`](RuntimeLoop::handle_command).
    fn drain_commands(&mut self) {
        while let Ok(command) = self.hub().try_recv_command() {
            self.handle_command(command);
        }
    }

    /// Processes one loop iteration: commands, engine events, snapshot.
    ///
    /// Non-blocking - embedded consumers interleave `pump` calls in
    /// their own event loop instead of running [`run`](RuntimeLoop::run).
    fn pump(&mut self) {
        self.drain_commands();
        self.drain_engine_events();
        self.publish_snapshot();
    }

    /// Runs the engine loop until [`is_shutdown`](RuntimeLoop::is_shutdown)
    /// reports `true`; `poll_interval` is the sleep between iterations.
    ///
    /// When systemd configured `WatchdogSec=` (`WATCHDOG_USEC`), the loop
    /// feeds [`sd_notify::watchdog`] at half the interval - a stalled
    /// loop misses pings and systemd restarts the daemon as hung.
    fn run(&mut self, poll_interval: Duration) {
        let watchdog_interval = sd_notify::watchdog_interval();
        let mut last_ping = Instant::now();
        loop {
            self.pump();
            if self.is_shutdown() {
                break;
            }
            if let Some(interval) = watchdog_interval
                && last_ping.elapsed() >= interval / 2
            {
                let _ = sd_notify::watchdog();
                last_ping = Instant::now();
            }
            thread::sleep(poll_interval);
        }
    }
}

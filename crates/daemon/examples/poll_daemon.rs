//! Reference daemon: the **sleep-poll** loop shape.
//!
//! For engines whose truth is pull-based - an OS state table, a
//! process registry - a dedicated thread polls on an interval. This
//! is `process-managerd`'s shape.
//!
//! Wiring: `#[tokio::main]` awaits the shutdown signal while a worker
//! thread runs [`RuntimeLoop::run`], which drains commands, drains
//! engine events, publishes the snapshot and feeds the systemd
//! watchdog automatically per iteration. `ServiceUnit::install`
//! provides the `install-service` subcommand.

use smearor_commons_daemon::DaemonSnapshot;
use smearor_commons_daemon::RuntimeHub;
use smearor_commons_daemon::RuntimeLoop;
use smearor_commons_daemon::ServiceUnit;
use smearor_commons_daemon::init_tracing;
use smearor_commons_daemon::sd_notify;
use smearor_commons_daemon::wait_for_shutdown_and_stopping;
use std::thread;
use std::time::Duration;
use tracing::info;

/// Control commands - real daemons carry `Reply<T, E>` oneshots here.
#[derive(Debug)]
enum Command {
    /// Increment the counter.
    Bump,
    /// Stop the engine loop.
    Shutdown,
}

/// Domain events - published for interface subscribers.
#[derive(Debug, Clone)]
#[allow(dead_code)]
enum Event {
    /// The counter changed.
    Bumped(u64),
}

/// `EngineSnapshot` in a real daemon - the counter is the state.
type Snapshot = DaemonSnapshot<u64>;

/// Poll interval - the detection latency bound.
const LOOP_INTERVAL: Duration = Duration::from_millis(250);

struct EngineRuntime {
    hub: RuntimeHub<Event, Snapshot, Command>,
    shutdown: bool,
    counter: u64,
    published: u64,
}

impl RuntimeLoop for EngineRuntime {
    type Event = Event;
    type Snapshot = Snapshot;
    type Command = Command;

    fn hub(&mut self) -> &mut RuntimeHub<Event, Snapshot, Command> {
        &mut self.hub
    }

    fn is_shutdown(&self) -> bool {
        self.shutdown
    }

    fn handle_command(&mut self, command: Command) {
        match command {
            Command::Bump => {
                self.counter += 1;
                self.hub.publish_event(Event::Bumped(self.counter));
            }
            Command::Shutdown => self.shutdown = true,
        }
    }

    /// A real engine drains its own event source here (reaper output,
    /// device events) and translates it into `DomainEvent`s.
    fn drain_engine_events(&mut self) {}

    fn publish_snapshot(&mut self) {
        if self.counter != self.published {
            self.published = self.counter;
            self.hub.publish_state(self.counter);
        }
    }
}

/// `install-service` — writes + enables the user unit.
fn install_service() -> Result<(), smearor_commons_daemon::DaemonError> {
    ServiceUnit::new("poll-daemon", "sleep-poll reference daemon").install(true).map(|_| ())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing(None)?;

    if std::env::args().any(|arg| arg == "install-service") {
        return install_service().map_err(Into::into);
    }

    let (hub, handle) = RuntimeHub::new_with_state(0);
    let mut runtime = EngineRuntime {
        hub,
        shutdown: false,
        counter: 0,
        published: 0,
    };
    let runtime_thread = thread::spawn(move || {
        runtime.run(LOOP_INTERVAL);
        runtime
    });
    info!("engine runtime started");
    let _ = sd_notify::ready();
    // Interface side: commands travel through the cloneable handle.
    let _ = handle.try_send_command(Command::Bump);

    wait_for_shutdown_and_stopping().await?;
    info!("shutdown signal received");
    if handle.try_send_command(Command::Shutdown).is_err() {
        return Ok(());
    }
    runtime_thread.join().ok();
    info!("poll-daemon stopped");
    Ok(())
}

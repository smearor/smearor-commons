//! Reference daemon: the **async `select!`** loop shape.
//!
//! For engines whose truth is push-based with deadlines - commands
//! arriving on channels, timers, end-signals - the loop selects over
//! its sources. This is `memod`'s/`wallpaperd`'s shape.
//!
//! Wiring: no engine thread needed - `#[tokio::main]` runs the loop
//! itself. One `select!` arm per source: commands, the shutdown
//! signal, the watchdog feeder, periodic work.

use smearor_commons_daemon::DaemonSnapshot;
use smearor_commons_daemon::RuntimeHub;
use smearor_commons_daemon::ServiceUnit;
use smearor_commons_daemon::init_tracing;
use smearor_commons_daemon::sd_notify;
use smearor_commons_daemon::wait_for_shutdown_and_stopping;
use std::time::Duration;
use tracing::info;

/// Control commands - sent through the handle by interfaces.
#[derive(Debug)]
#[allow(dead_code)]
enum Command {
    /// Increment the counter.
    Bump,
}

/// Domain events - published for interface subscribers.
#[derive(Debug, Clone)]
#[allow(dead_code)]
enum Event {
    /// The counter changed.
    Bumped(u64),
}

/// `install-service` — writes + enables the user unit.
fn install_service() -> Result<(), smearor_commons_daemon::DaemonError> {
    ServiceUnit::new("select-daemon", "async select! reference daemon").install(true).map(|_| ())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing(None)?;

    if std::env::args().any(|arg| arg == "install-service") {
        return install_service().map_err(Into::into);
    }

    let (mut hub, handle) = RuntimeHub::<Event, DaemonSnapshot<u64>, Command>::new_with_state(0);
    let mut watchdog = sd_notify::Watchdog::new();
    let mut tick = tokio::time::interval(Duration::from_secs(1));
    let mut counter = 0u64;
    info!("engine runtime started");
    let _ = sd_notify::ready();
    // Interface side: send a command through the cloneable handle.
    let _ = handle.try_send_command(Command::Bump);

    loop {
        tokio::select! {
            command = hub.commands.recv() => {
                let Some(command) = command else { break };
                match command {
                    Command::Bump => {
                        counter += 1;
                        hub.publish_event(Event::Bumped(counter));
                        hub.publish_state(counter);
                    }
                }
            }
            // The signal arm resolves on SIGTERM/SIGINT and already
            // sent STOPPING=1 - the loop just exits.
            result = wait_for_shutdown_and_stopping() => {
                info!("shutdown signal received (result={result:?})");
                break;
            }
            // Disarmed without WATCHDOG_USEC - pends forever, costs nothing.
            _ = watchdog.feed_when_due() => {}
            // Periodic domain work: playlist advance, persistence
            // deadline - whatever the engine schedules.
            _ = tick.tick() => {}
        }
    }
    // Final work before exit: state flush, child teardown.
    info!("select-daemon stopped");
    Ok(())
}

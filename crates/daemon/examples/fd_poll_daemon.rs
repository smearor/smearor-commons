//! Reference daemon: the **blocking fd-poll** loop shape.
//!
//! For engines driven by a kernel file descriptor - an evdev
//! multitouch device, an inotify watch - the loop blocks in
//! `poll(fd, timeout)` and cannot await anything. This is
//! `tangible-objectsd`'s shape.
//!
//! Wiring: no tokio runtime on the engine path at all. A
//! [`ShutdownFlag`] spawns a small waiter thread that flips an
//! `AtomicBool` on the signal (after `STOPPING=1`); the loop polls
//! `is_set()` per turn. [`sd_notify::PollWatchdog`] feeds once per
//! turn, throttled internally.

use smearor_commons_daemon::DaemonSnapshot;
use smearor_commons_daemon::RuntimeHub;
use smearor_commons_daemon::ServiceUnit;
use smearor_commons_daemon::ShutdownFlag;
use smearor_commons_daemon::init_tracing;
use smearor_commons_daemon::sd_notify;
use std::thread;
use std::time::Duration;
use tracing::info;

/// Control commands - `Bump` exists for interface senders; the
/// example loop only drains it.
#[derive(Debug)]
#[allow(dead_code)]
enum Command {
    /// Increment the counter.
    Bump,
}

/// Domain events - published to the broadcast channel; the example
/// has no subscribers.
#[derive(Debug, Clone)]
#[allow(dead_code)]
enum Event {
    /// The counter changed.
    Bumped(u64),
}

/// The device-poll timeout - also the housekeeping cadence.
const POLL_TIMEOUT: Duration = Duration::from_millis(250);

/// `install-service` — writes + enables the user unit.
fn install_service() -> Result<(), smearor_commons_daemon::DaemonError> {
    ServiceUnit::new("fd-poll-daemon", "fd-poll reference daemon").install(true).map(|_| ())
}

/// Sync `main` - the fd loop owns the thread, no runtime here.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing(None)?;

    if std::env::args().any(|arg| arg == "install-service") {
        return install_service().map_err(Into::into);
    }

    let (mut hub, handle) = RuntimeHub::<Event, DaemonSnapshot<u64>, Command>::new_with_state(0);
    let shutdown = ShutdownFlag::spawn();
    let mut watchdog = sd_notify::PollWatchdog::new();
    let mut counter = 0u64;
    info!("engine runtime started");
    let _ = sd_notify::ready();
    // Interface side: send a command through the cloneable handle.
    let _ = handle.try_send_command(Command::Bump);

    loop {
        let _ = watchdog.feed();
        // A real loop blocks in `libc::poll(device_fd, POLLIN, 250)`
        // here - waking on hardware input or the housekeeping timeout.
        thread::sleep(POLL_TIMEOUT);
        if shutdown.is_set() {
            info!("shutdown signal received");
            break;
        }
        while let Ok(command) = hub.try_recv_command() {
            match command {
                Command::Bump => {
                    counter += 1;
                    hub.publish_event(Event::Bumped(counter));
                    hub.publish_state(counter);
                }
            }
        }
    }
    info!("fd-poll-daemon stopped");
    Ok(())
}

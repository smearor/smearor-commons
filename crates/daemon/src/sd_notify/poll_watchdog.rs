//! The [`PollWatchdog`] feeder for synchronous engine loops.

use crate::sd_notify::watchdog;
use crate::sd_notify::watchdog_interval;
use std::io;
use std::time::Duration;
use std::time::Instant;

/// Watchdog feeder for synchronous engine loops.
///
/// The async [`crate::sd_notify::Watchdog`] pends as a `select!` arm;
/// synchronous loops - a blocking `poll` on a device fd - call
/// [`Self::feed`] once per iteration instead:
///
/// ```ignore
/// let mut watchdog = PollWatchdog::new();
/// loop {
///     watchdog.feed();
///     // ... poll(timeout), process events ...
/// }
/// ```
///
/// Disarmed outside `Type=notify` units with `WatchdogSec`: when
/// [`watchdog_interval`] is `None`, [`Self::feed`] is a cheap branch
/// and no datagram is sent. Like [`crate::sd_notify::Watchdog`] it
/// feeds at half the configured interval.
pub struct PollWatchdog {
    /// Configured `WatchdogSec`; `None` outside notify units - no
    /// datagrams are sent then.
    interval: Option<Duration>,
    /// Last `WATCHDOG=1` send; throttles feeds to `interval / 2`.
    last_feed: Instant,
}

impl PollWatchdog {
    /// Arms the feeder from `$WATCHDOG_USEC`; disarmed when unset.
    pub fn new() -> Self {
        Self {
            interval: watchdog_interval(),
            last_feed: Instant::now(),
        }
    }

    /// Sends `WATCHDOG=1` once half the configured interval elapsed.
    /// Called once per loop turn (every `poll` wake); cheap when
    /// disarmed or inside the throttle window.
    pub fn feed(&mut self) -> Option<io::Result<bool>> {
        let interval = self.interval?;
        if self.last_feed.elapsed() < interval / 2 {
            return None;
        }
        self.last_feed = Instant::now();
        Some(watchdog())
    }
}

impl Default for PollWatchdog {
    /// [`PollWatchdog::new`].
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disarmed_without_watchdog_usec() {
        // No WATCHDOG_USEC in the test environment - the feeder is
        // disarmed and `feed` does nothing.
        let mut watchdog = PollWatchdog::new();
        assert!(watchdog.interval.is_none());
        assert!(watchdog.feed().is_none());
    }
}

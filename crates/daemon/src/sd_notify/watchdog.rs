//! The [`Watchdog`] feeder for `async select!` engine loops.

use crate::sd_notify::watchdog;
use crate::sd_notify::watchdog_interval;
use std::future::pending;
use std::io;
use tokio::time::Interval;

/// Watchdog feeder for `async select!` engine loops.
///
/// [`crate::RuntimeLoop::run`] feeds the watchdog automatically; loops
/// that `select!` over several branches instead add one arm per
/// feeder:
///
/// ```ignore
/// let mut watchdog = Watchdog::new();
/// loop {
///     tokio::select! {
///         command = hub.commands.recv() => { /* ... */ }
///         _ = watchdog.feed_when_due() => {}
///     }
/// }
/// ```
///
/// Disarmed outside `Type=notify` units with `WatchdogSec`: when
/// [`watchdog_interval`] is `None`, [`Self::feed_when_due`] pends
/// forever - the branch never fires and no datagram is sent.
pub struct Watchdog {
    /// The feed interval (`watchdog_interval() / 2`), `None` when
    /// systemd configured no watchdog.
    interval: Option<Interval>,
}

impl Watchdog {
    /// Arms the feeder from `$WATCHDOG_USEC`; disarmed when unset.
    pub fn new() -> Self {
        Self {
            interval: watchdog_interval().map(|interval| tokio::time::interval(interval / 2)),
        }
    }

    /// Waits for the next feed point and sends `WATCHDOG=1`.
    ///
    /// Pends forever when disarmed - safe as a permanently inactive
    /// `select!` branch. Interval ticks come slightly ahead of the
    /// configured deadline (`interval / 2`); the first tick fires
    /// immediately, which is a harmless extra feed.
    pub async fn feed_when_due(&mut self) -> io::Result<bool> {
        match &mut self.interval {
            Some(interval) => {
                interval.tick().await;
                watchdog()
            }
            None => pending().await,
        }
    }
}

impl Default for Watchdog {
    /// [`Watchdog::new`].
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test]
    async fn disarmed_without_watchdog_usec() {
        // No WATCHDOG_USEC in the test environment - the feeder is
        // disarmed and `feed_when_due` pends instead of firing.
        let mut watchdog = Watchdog::new();
        assert!(watchdog.interval.is_none());
        let elapsed = tokio::time::timeout(Duration::from_millis(50), watchdog.feed_when_due()).await;
        assert!(elapsed.is_err());
    }
}

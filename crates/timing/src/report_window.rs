//! `ReportWindow` — a recurring "every N seconds" gate.
//!
//! The pacing half of periodic metrics: record calls accumulate
//! freely, [`ReportWindow::due`] answers whether the report interval
//! elapsed since the last report — and restarts the window when it
//! did, so consumers emit on a fixed cadence no matter how often
//! samples arrive.

use std::time::Duration;
use std::time::Instant;

/// A recurring report deadline — see the module docs.
#[derive(Debug)]
pub struct ReportWindow {
    /// The report cadence.
    every: Duration,
    /// When the current window opened.
    last: Instant,
}

impl ReportWindow {
    /// A window reporting every `every`.
    pub fn new(every: Duration) -> Self {
        Self { every, last: Instant::now() }
    }

    /// The configured cadence.
    pub fn every(&self) -> Duration {
        self.every
    }

    /// Time since the window opened (since `new` or the last `due`).
    pub fn elapsed(&self) -> Duration {
        self.last.elapsed()
    }

    /// `true` once `every` elapsed — and restarts the window, so the
    /// next `due` counts a fresh interval. `false` leaves the window
    /// untouched.
    pub fn due(&mut self) -> bool {
        if self.last.elapsed() < self.every {
            return false;
        }
        self.last = Instant::now();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::ReportWindow;
    use std::time::Duration;

    #[test]
    fn fresh_window_is_not_due() {
        let mut window = ReportWindow::new(Duration::from_secs(60));
        assert!(!window.due());
        assert_eq!(window.every(), Duration::from_secs(60));
    }

    #[test]
    fn zero_window_is_always_due() {
        let mut window = ReportWindow::new(Duration::ZERO);
        assert!(window.due());
        assert!(window.due());
    }

    #[test]
    fn due_restarts_the_window() {
        let mut window = ReportWindow::new(Duration::ZERO);
        assert!(window.due());
        assert!(window.elapsed() < Duration::from_secs(1));
    }
}

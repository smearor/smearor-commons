//! `Stat` — a running average+peak accumulator reset on each report.
//!
//! The sampling half of pipeline metrics: input handlers, sim steps,
//! raster workers and frame consumers each fold their durations into
//! one `Stat` per stage, then a periodic report drains the window via
//! [`Stat::take`] (which resets it either way). Pair with
//! [`crate::ReportWindow`] for the "every N seconds" gate — the stage
//! set and the log format stay with the consumer.

use std::time::Duration;

/// A running average+peak accumulator — see the module docs.
#[derive(Debug, Default)]
pub struct Stat {
    /// Samples since the last [`take`](Self::take).
    count: u32,
    /// Sum of the recorded durations, microseconds.
    sum_us: u128,
    /// The worst sample in the window.
    max_us: u128,
}

impl Stat {
    /// An empty accumulator.
    pub fn new() -> Self {
        Self::default()
    }

    /// Folds one duration in.
    pub fn record(&mut self, duration: Duration) {
        self.count += 1;
        self.sum_us += duration.as_micros();
        self.max_us = self.max_us.max(duration.as_micros());
    }

    /// Samples recorded since the last [`take`](Self::take) — the
    /// "did anything land" check a reporter makes before emitting.
    pub fn samples(&self) -> u32 {
        self.count
    }

    /// `(avg_ms, max_ms)` of the window — `None` while no samples
    /// landed; resets the accumulator either way.
    pub fn take(&mut self) -> Option<(f64, f64)> {
        let out = (self.count > 0).then(|| (self.sum_us as f64 / f64::from(self.count) / 1000.0, self.max_us as f64 / 1000.0));
        *self = Self::default();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::Stat;
    use std::time::Duration;

    #[test]
    fn empty_take_yields_none() {
        let mut stat = Stat::new();
        assert_eq!(stat.samples(), 0);
        assert!(stat.take().is_none());
    }

    #[test]
    fn take_reports_average_and_max() {
        let mut stat = Stat::new();
        stat.record(Duration::from_millis(10));
        stat.record(Duration::from_millis(20));
        stat.record(Duration::from_millis(30));
        let (avg, max) = stat.take().unwrap_or_else(|| panic!("samples recorded"));
        assert_eq!(avg, 20.0);
        assert_eq!(max, 30.0);
    }

    #[test]
    fn take_resets_the_window() {
        let mut stat = Stat::new();
        stat.record(Duration::from_millis(5));
        assert!(stat.take().is_some());
        assert_eq!(stat.samples(), 0);
        assert!(stat.take().is_none());
        stat.record(Duration::from_millis(7));
        let (avg, max) = stat.take().unwrap_or_else(|| panic!("one sample"));
        assert_eq!((avg, max), (7.0, 7.0));
    }

    #[test]
    fn sub_millisecond_samples_still_average() {
        let mut stat = Stat::new();
        stat.record(Duration::from_micros(500));
        stat.record(Duration::from_micros(1500));
        let (avg, _) = stat.take().unwrap_or_else(|| panic!("samples recorded"));
        assert!((avg - 1.0).abs() < f64::EPSILON);
    }
}

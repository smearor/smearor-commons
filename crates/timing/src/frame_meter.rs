//! `FrameMeter` — measures the rate frames actually arrive at.
//!
//! The complement of [`crate::FrameLimiter`]: where the limiter *gates*
//! renders to a cap, the meter *observes* a stream of rendered (or
//! processed) frames and reports their rate. A producer calls
//! [`FrameMeter::record`] per frame; a metrics readout calls
//! [`FrameMeter::sample`] and gets the `FrameRate` achieved since the
//! previous sample — `None` on the very first call, so a dashboard can
//! show a placeholder instead of a meaningless spike.
//!
//! Two consumer shapes motivated the design: callers who own a
//! monotonic counter anyway can keep it and call [`FrameMeter::sample`]
//! on a `FrameMeter` they share, or let the meter own the count and use
//! [`FrameMeter::record`]/[`FrameMeter::frames`]. All methods take
//! `&self` and the meter is `Send + Sync` — a render thread records
//! while a metrics thread samples. Like [`crate::FrameLimiter`], the
//! sample read/store pair is not one atomic transaction: racing
//! `sample` calls may both measure against the same baseline. The
//! meter approximates cadence, it does not provide mutual exclusion.

use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::Instant;

use crate::FrameRate;

/// An instrument counting frames and reporting their achieved rate —
/// see the module docs.
#[derive(Debug)]
pub struct FrameMeter {
    /// The clock all timestamps and `elapsed` are relative to.
    epoch: Instant,
    /// Total frames recorded since `epoch` or `reset`.
    frames: AtomicU64,
    /// Nanos since `epoch` of the previous `sample` call; `u64::MAX`
    /// before the first one or after `reset`.
    prev_sample_nanos: AtomicU64,
    /// `frames` at the previous `sample` call.
    prev_sample_frames: AtomicU64,
    /// `FrameRate::as_f64().to_bits()` of the latest `sample` result;
    /// `u64::MAX` while none was taken.
    last_rate_bits: AtomicU64,
}

impl FrameMeter {
    /// A meter starting its clock and count now.
    pub fn new() -> Self {
        Self {
            epoch: Instant::now(),
            frames: AtomicU64::new(0),
            prev_sample_nanos: AtomicU64::new(u64::MAX),
            prev_sample_frames: AtomicU64::new(0),
            last_rate_bits: AtomicU64::new(u64::MAX),
        }
    }

    /// Records one rendered frame.
    pub fn record(&self) {
        self.frames.fetch_add(1, Ordering::Relaxed);
    }

    /// Records `n` frames that arrived in bulk.
    pub fn record_frames(&self, n: u64) {
        self.frames.fetch_add(n, Ordering::Relaxed);
    }

    /// Total frames recorded since `new` or `reset`.
    pub fn frames(&self) -> u64 {
        self.frames.load(Ordering::Relaxed)
    }

    /// Wall time since `new` or `reset`.
    pub fn elapsed(&self) -> Duration {
        self.epoch.elapsed()
    }

    /// The rate achieved since the previous `sample` call — `(frames
    /// gained) / (time elapsed)`, stored as the new baseline and
    /// readable again through [`Self::last_rate`]. `None` before the
    /// first sample, so displays can show a placeholder rather than a
    /// bogus instantaneous value.
    pub fn sample(&self) -> Option<FrameRate> {
        self.sample_total(self.frames())
    }

    /// Like [`Self::sample`], but for callers who own a monotonic
    /// frame counter outside the meter (an engine metrics struct, a
    /// compositor counter): pass the current `total`, the meter keeps
    /// the baseline. When the count lives inside the meter, use
    /// [`Self::sample`].
    pub fn sample_total(&self, total: u64) -> Option<FrameRate> {
        let elapsed_nanos = self.epoch.elapsed().as_nanos() as u64;
        let prev_nanos = self.prev_sample_nanos.swap(elapsed_nanos, Ordering::Relaxed);
        let prev_frames = self.prev_sample_frames.swap(total, Ordering::Relaxed);
        if prev_nanos == u64::MAX {
            return None;
        }
        let rate = FrameRate::new(total.saturating_sub(prev_frames) as f64 / (elapsed_nanos.saturating_sub(prev_nanos) as f64 / 1e-9).max(1e-9));
        self.last_rate_bits.store(rate.as_f64().to_bits(), Ordering::Relaxed);
        Some(rate)
    }

    /// The rate of the last [`Self::sample`] call without sampling again.
    pub fn last_rate(&self) -> Option<FrameRate> {
        let bits = self.last_rate_bits.load(Ordering::Relaxed);
        (bits != u64::MAX).then(|| FrameRate::new(f64::from_bits(bits)))
    }

    /// The mean rate over the meter's whole lifetime — `None` when
    /// called in the same instant as `new`.
    pub fn average(&self) -> Option<FrameRate> {
        let secs = self.epoch.elapsed().as_secs_f64();
        (secs > 0.0).then(|| FrameRate::new(self.frames() as f64 / secs))
    }

    /// Clears the count and all sampled baselines; the epoch restarts.
    pub fn reset(&mut self) {
        self.epoch = Instant::now();
        self.frames.store(0, Ordering::Relaxed);
        self.prev_sample_nanos.store(u64::MAX, Ordering::Relaxed);
        self.prev_sample_frames.store(0, Ordering::Relaxed);
        self.last_rate_bits.store(u64::MAX, Ordering::Relaxed);
    }
}

impl Default for FrameMeter {
    /// A meter starting its clock and count now — same as [`FrameMeter::new`].
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::FrameMeter;
    use std::time::Duration;

    #[test]
    fn meter_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<FrameMeter>();
    }

    #[test]
    fn record_counts_frames() {
        let meter = FrameMeter::new();
        meter.record();
        meter.record_frames(4);
        assert_eq!(meter.frames(), 5);
    }

    #[test]
    fn first_sample_reports_none() {
        let meter = FrameMeter::new();
        assert!(meter.sample().is_none());
        assert!(meter.last_rate().is_none());
    }

    #[test]
    fn second_sample_measures_the_delta() {
        let meter = FrameMeter::new();
        assert!(meter.sample().is_none(), "baseline sample");
        std::thread::sleep(Duration::from_millis(10));
        meter.record_frames(5);
        let rate = meter.sample().map(|r| r.as_f64());
        assert!(rate.is_some_and(|r| r > 0.0 && r < 10_000.0), "rate {rate:?} must reflect 5 frames over the sleep window");
        assert_eq!(rate, meter.last_rate().map(|r| r.as_f64()), "last_rate mirrors the sample");
    }

    #[test]
    fn sample_total_meters_an_external_counter() {
        let meter = FrameMeter::new();
        assert!(meter.sample_total(100).is_none(), "baseline sample");
        std::thread::sleep(Duration::from_millis(10));
        let rate = meter.sample_total(105).map(|r| r.as_f64());
        assert!(rate.is_some_and(|r| r > 0.0), "rate {rate:?} must reflect the 5-frame gain");
        assert_eq!(meter.frames(), 0, "external totals do not touch the internal count");
    }

    #[test]
    fn average_covers_the_lifetime() {
        let meter = FrameMeter::new();
        meter.record_frames(3);
        std::thread::sleep(Duration::from_millis(5));
        let avg = meter.average();
        assert!(avg.is_some_and(|r| r.as_f64() > 0.0), "lifetime mean must be positive");
    }

    #[test]
    fn reset_restores_pristine_state() {
        let mut meter = FrameMeter::new();
        meter.record();
        meter.sample();
        meter.reset();
        assert_eq!(meter.frames(), 0);
        assert!(meter.sample().is_none(), "reset forgets the baseline");
    }
}

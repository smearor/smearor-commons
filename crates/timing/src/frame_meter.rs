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
//!
//! Beyond rates, [`FrameMeter::record_frame_time`] tracks *frame time*
//! statistics — jank a plain fps number hides: mean/worst/EMA-smoothed
//! deltas plus [`FrameStats::overruns`], the count of frames exceeding
//! the [`FrameMeter::set_target`] budget.

use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::Instant;

use crate::AtomicFrameCount;
use crate::FrameCount;
use crate::FrameRate;
use crate::FrameStats;
use crate::Smoothing;

/// An instrument counting frames and reporting their achieved rate —
/// see the module docs.
#[derive(Debug)]
pub struct FrameMeter {
    /// The clock all timestamps and `elapsed` are relative to.
    epoch: Instant,
    /// Total frames recorded since `epoch` or `reset`.
    frames: AtomicFrameCount,
    /// Nanos since `epoch` of the previous `sample` call; `u64::MAX`
    /// before the first one or after `reset`.
    prev_sample_nanos: AtomicU64,
    /// `frames` at the previous `sample` call.
    prev_sample_frames: AtomicU64,
    /// `FrameRate::as_f64().to_bits()` of the latest `sample` result;
    /// `u64::MAX` while none was taken.
    last_rate_bits: AtomicU64,
    /// Frame-time samples recorded via `record_frame_time`.
    dt_samples: AtomicU64,
    /// Sum of all sampled frame times in nanos — the `mean` dividend.
    dt_sum_nanos: AtomicU64,
    /// Worst single frame time in nanos.
    dt_max_nanos: AtomicU64,
    /// EMA-smoothed frame time in nanos as f64 bits; `NaN` until the
    /// first `record_frame_time`.
    dt_ema_bits: AtomicU64,
    /// The `set_target` budget in nanos; `0` counts no overruns.
    budget_nanos: AtomicU64,
    /// Frames exceeding `budget_nanos`.
    overruns: AtomicU64,
}

impl FrameMeter {
    /// A meter starting its clock and count now.
    pub fn new() -> Self {
        Self {
            epoch: Instant::now(),
            frames: AtomicFrameCount::new(),
            prev_sample_nanos: AtomicU64::new(u64::MAX),
            prev_sample_frames: AtomicU64::new(0),
            last_rate_bits: AtomicU64::new(u64::MAX),
            dt_samples: AtomicU64::new(0),
            dt_sum_nanos: AtomicU64::new(0),
            dt_max_nanos: AtomicU64::new(0),
            dt_ema_bits: AtomicU64::new(f64::NAN.to_bits()),
            budget_nanos: AtomicU64::new(0),
            overruns: AtomicU64::new(0),
        }
    }

    /// Records one rendered frame.
    pub fn record(&self) {
        self.frames.add(1);
    }

    /// Records `n` frames that arrived in bulk.
    pub fn record_frames(&self, n: u64) {
        self.frames.add(n);
    }

    /// Total frames recorded since `new` or `reset`.
    pub fn frames(&self) -> FrameCount {
        self.frames.get()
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
        self.sample_total(self.frames().as_u64())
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
        (secs > 0.0).then(|| FrameRate::new(self.frames().as_u64() as f64 / secs))
    }

    /// Records one frame's duration — feeds [`Self::stats`]. This is
    /// the frame-time track, independent of the frame-count track:
    /// callers measuring *when* frames arrive use `record`; callers
    /// measuring *how long* each took use this.
    pub fn record_frame_time(&self, dt: Duration) {
        let nanos = dt.as_nanos() as u64;
        self.dt_samples.fetch_add(1, Ordering::Relaxed);
        self.dt_sum_nanos.fetch_add(nanos, Ordering::Relaxed);
        self.dt_max_nanos.fetch_max(nanos, Ordering::Relaxed);
        let prev = f64::from_bits(self.dt_ema_bits.load(Ordering::Relaxed));
        let next = if prev.is_nan() {
            nanos as f64
        } else {
            prev + (nanos as f64 - prev) * Smoothing::DEFAULT.as_f64()
        };
        self.dt_ema_bits.store(next.to_bits(), Ordering::Relaxed);
        let budget = self.budget_nanos.load(Ordering::Relaxed);
        if budget > 0 && nanos > budget {
            self.overruns.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Sets the target rate for [`FrameStats::overruns`] — frames
    /// taking longer than `rate.frame_budget()` count as jank.
    /// `None` disables overrun counting.
    pub fn set_target(&self, rate: Option<FrameRate>) {
        self.budget_nanos
            .store(rate.map_or(0, |r| r.frame_budget().as_nanos() as u64), Ordering::Relaxed);
    }

    /// The configured overrun budget, if any.
    pub fn target(&self) -> Option<FrameRate> {
        let nanos = self.budget_nanos.load(Ordering::Relaxed);
        (nanos > 0).then(|| FrameRate::new(1e9 / nanos as f64))
    }

    /// A snapshot of the frame-time track — see [`FrameStats`].
    pub fn stats(&self) -> FrameStats {
        let samples = self.dt_samples.load(Ordering::Relaxed);
        let ema = f64::from_bits(self.dt_ema_bits.load(Ordering::Relaxed));
        FrameStats {
            samples: FrameCount::new(samples),
            mean: Duration::from_nanos(self.dt_sum_nanos.load(Ordering::Relaxed).checked_div(samples.max(1)).unwrap_or(0)),
            max: Duration::from_nanos(self.dt_max_nanos.load(Ordering::Relaxed)),
            smoothed: if ema.is_nan() { Duration::ZERO } else { Duration::from_nanos(ema as u64) },
            overruns: FrameCount::new(self.overruns.load(Ordering::Relaxed)),
        }
    }

    /// Clears the count and all sampled baselines; the epoch restarts.
    pub fn reset(&mut self) {
        self.epoch = Instant::now();
        self.frames.set(FrameCount::default());
        self.prev_sample_nanos.store(u64::MAX, Ordering::Relaxed);
        self.prev_sample_frames.store(0, Ordering::Relaxed);
        self.last_rate_bits.store(u64::MAX, Ordering::Relaxed);
        self.dt_samples.store(0, Ordering::Relaxed);
        self.dt_sum_nanos.store(0, Ordering::Relaxed);
        self.dt_max_nanos.store(0, Ordering::Relaxed);
        self.dt_ema_bits.store(f64::NAN.to_bits(), Ordering::Relaxed);
        self.budget_nanos.store(0, Ordering::Relaxed);
        self.overruns.store(0, Ordering::Relaxed);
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
    use crate::FrameCount;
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
        assert_eq!(meter.frames(), FrameCount::new(5));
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
        assert_eq!(meter.frames(), FrameCount::default(), "external totals do not touch the internal count");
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
    fn frame_time_stats_accumulate() {
        let meter = FrameMeter::new();
        meter.record_frame_time(Duration::from_millis(10));
        meter.record_frame_time(Duration::from_millis(30));
        let stats = meter.stats();
        assert_eq!(stats.samples, FrameCount::new(2));
        assert_eq!(stats.mean, Duration::from_millis(20));
        assert_eq!(stats.max, Duration::from_millis(30));
        assert_eq!(stats.smoothed, Duration::from_millis(12), "EMA seeds at 10 ms, then drifts toward 30");
    }

    #[test]
    fn overruns_count_frames_past_budget() {
        let meter = FrameMeter::new();
        meter.set_target(Some(crate::FrameRate::new(100.0))); // 10 ms budget
        meter.record_frame_time(Duration::from_millis(8));
        meter.record_frame_time(Duration::from_millis(12));
        meter.record_frame_time(Duration::from_millis(30));
        assert_eq!(meter.stats().overruns, FrameCount::new(2));
        assert!(meter.target().is_some_and(|r| r.as_f64() > 99.0 && r.as_f64() < 101.0));
        meter.set_target(None);
        meter.record_frame_time(Duration::from_secs(1));
        assert_eq!(meter.stats().overruns, FrameCount::new(2), "no budget, no counting");
    }

    #[test]
    fn reset_restores_pristine_state() {
        let mut meter = FrameMeter::new();
        meter.record();
        meter.sample();
        meter.reset();
        assert_eq!(meter.frames(), FrameCount::default());
        assert!(meter.sample().is_none(), "reset forgets the baseline");
    }
}

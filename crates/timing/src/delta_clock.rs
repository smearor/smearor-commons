//! `DeltaClock` — the per-frame wall-clock delta a loop consumes.
//!
//! Every frame loop computes `dt = last.elapsed()` by hand — and then
//! usually wants a *smoothed* dt as well, because raw per-frame deltas
//! jitter (GC pauses, scheduling) and integrators fed noisy `dt`
//! produce visible jitter of their own. `DeltaClock` owns the `last`
//! timestamp and returns a [`DeltaTick`] with the raw and an
//! exponentially-smoothed delta.
//!
//! Feeding a [`crate::FixedTimestep`] is the canonical pairing:
//! `step.push(clock.tick().dt)`.
//!
//! Tick discipline is sequential by nature — each [`DeltaClock::tick`]
//! moves the baseline — so methods take `&mut self`, unlike the
//! shareable [`crate::FrameLimiter`]/[`crate::FrameMeter`].

use std::time::Duration;
use std::time::Instant;

use crate::Smoothing;
use crate::delta_tick::DeltaTick;

/// A frame-delta sampler with EMA smoothing — see the module docs.
#[derive(Debug)]
pub struct DeltaClock {
    /// The instant of the previous `tick`.
    last: Instant,
    /// The clock's origin for [`Self::elapsed`].
    epoch: Instant,
    /// EMA weight of the newest sample.
    smoothing: Smoothing,
    /// The running EMA of `dt`; `None` until the first tick seeds it.
    smoothed_dt: Option<Duration>,
}

impl DeltaClock {
    /// A clock starting now, smoothing with [`Smoothing::DEFAULT`].
    pub fn new() -> Self {
        Self::with_smoothing(Smoothing::DEFAULT)
    }

    /// A clock smoothing `dt` with EMA weight `smoothing` —
    /// `Smoothing::OFF` never adapts (smoothed stays at the first
    /// sample), `Smoothing::FULL` disables smoothing entirely
    /// (`smoothed == dt`).
    pub fn with_smoothing(smoothing: Smoothing) -> Self {
        Self {
            last: Instant::now(),
            epoch: Instant::now(),
            smoothing,
            smoothed_dt: None,
        }
    }

    /// The current EMA weight.
    pub fn smoothing(&self) -> Smoothing {
        self.smoothing
    }

    /// Sets the EMA weight.
    pub fn set_smoothing(&mut self, smoothing: Smoothing) {
        self.smoothing = smoothing;
    }

    /// Records a tick: the wall time since the previous `tick` (or
    /// `new`) becomes `dt`, folded into the EMA as `smoothed`.
    pub fn tick(&mut self) -> DeltaTick {
        let dt = self.last.elapsed();
        self.last = Instant::now();
        let alpha = self.smoothing.as_f64();
        // Deltas are signed — Duration is unsigned, so the direction
        // picks the branch instead of a subtraction that could underflow.
        let smoothed = match self.smoothed_dt {
            None => dt,
            Some(ema) if dt >= ema => ema + (dt - ema).mul_f64(alpha),
            Some(ema) => ema - (ema - dt).mul_f64(alpha),
        };
        self.smoothed_dt = Some(smoothed);
        DeltaTick { dt, smoothed }
    }

    /// Wall time since the clock started or was [`Self::reset`].
    pub fn elapsed(&self) -> Duration {
        self.epoch.elapsed()
    }

    /// Restarts the clock — the next `tick`'s `dt` measures from now
    /// and the EMA reseeds with it.
    pub fn reset(&mut self) {
        self.last = Instant::now();
        self.epoch = Instant::now();
        self.smoothed_dt = None;
    }
}

impl Default for DeltaClock {
    /// A clock starting now, smoothing with [`Smoothing::DEFAULT`].
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::DeltaClock;
    use crate::Smoothing;
    use std::time::Duration;

    #[test]
    fn first_tick_seeds_the_ema() {
        let mut clock = DeltaClock::new();
        let tick = clock.tick();
        assert_eq!(tick.smoothed, tick.dt, "the first sample is the seed");
    }

    #[test]
    fn alpha_one_passthrough_and_zero_holds() {
        let mut raw = DeltaClock::with_smoothing(Smoothing::FULL);
        raw.tick();
        let tick = raw.tick();
        assert_eq!(tick.smoothed, tick.dt, "alpha 1 disables smoothing");

        let mut frozen = DeltaClock::with_smoothing(Smoothing::OFF);
        let seed = frozen.tick().smoothed;
        std::thread::sleep(Duration::from_millis(5));
        assert_eq!(frozen.tick().smoothed, seed, "alpha 0 keeps the seed");
    }

    #[test]
    fn smoothing_clamps() {
        let mut clock = DeltaClock::with_smoothing(Smoothing::new(5.0));
        assert_eq!(clock.smoothing(), Smoothing::FULL);
        clock.set_smoothing(Smoothing::new(-1.0));
        assert_eq!(clock.smoothing(), Smoothing::OFF);
    }

    #[test]
    fn reset_reseeds() {
        let mut clock = DeltaClock::new();
        clock.tick();
        clock.reset();
        let tick = clock.tick();
        assert_eq!(tick.smoothed, tick.dt, "reset forgets the EMA");
    }
}

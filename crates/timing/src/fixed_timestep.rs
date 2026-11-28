//! `FixedTimestep` — the accumulator pattern for deterministic sims.
//!
//! Game loops and headless simulations integrate state in fixed `tick`
//! slices regardless of how fast frames arrive: wall-clock time is fed
//! via [`FixedTimestep::push`], whole due ticks are consumed by the
//! integrator, and [`FixedTimestep::alpha`] yields the sub-tick
//! remainder for render interpolation between the last and next state.
//!
//! To keep a stalled frame from forcing an unbounded catch-up burst,
//! a single `push` releases at most [`FixedTimestep::MAX_TICKS`] ticks;
//! the excess is discarded rather than queueing a spiral of death.

use std::time::Duration;

/// Accumulates wall-clock time and releases it in fixed `tick` slices.
#[derive(Debug)]
pub struct FixedTimestep {
    /// The configured slice length one simulation step covers.
    tick: Duration,
    /// Accumulated wall time not yet released as whole ticks.
    leftover: Duration,
}

impl FixedTimestep {
    /// Upper bound on ticks a single [`Self::push`] releases.
    pub const MAX_TICKS: u32 = 8;

    /// An accumulator stepping every `tick`.
    pub const fn new(tick: Duration) -> Self {
        Self {
            tick,
            leftover: Duration::ZERO,
        }
    }

    /// The configured slice length.
    pub const fn tick(&self) -> Duration {
        self.tick
    }

    /// Feeds `elapsed` wall time and returns how many whole `tick`s
    /// became due (capped at [`Self::MAX_TICKS`], excess discarded).
    pub fn push(&mut self, elapsed: Duration) -> u32 {
        self.leftover += elapsed;
        let ticks = (self.leftover.as_secs_f64() / self.tick.as_secs_f64()) as u32;
        if ticks > Self::MAX_TICKS {
            self.leftover = Duration::ZERO;
            return Self::MAX_TICKS;
        }
        self.leftover -= self.tick * ticks;
        ticks
    }

    /// The unconsumed sub-tick remainder.
    pub const fn leftover(&self) -> Duration {
        self.leftover
    }

    /// `leftover / tick` — the interpolation weight toward the next
    /// state when rendering between two fixed steps.
    pub fn alpha(&self) -> f64 {
        (self.leftover.as_secs_f64() / self.tick.as_secs_f64()).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::FixedTimestep;
    use std::time::Duration;

    #[test]
    fn whole_ticks_are_released_remainder_kept() {
        let mut step = FixedTimestep::new(Duration::from_millis(100));
        assert_eq!(step.push(Duration::from_millis(250)), 2);
        assert_eq!(step.leftover(), Duration::from_millis(50));
        assert!((step.alpha() - 0.5).abs() < 1e-6);
    }

    #[test]
    fn sub_tick_pushes_accumulate() {
        let mut step = FixedTimestep::new(Duration::from_millis(100));
        assert_eq!(step.push(Duration::from_millis(60)), 0);
        assert_eq!(step.push(Duration::from_millis(60)), 1);
        assert_eq!(step.leftover(), Duration::from_millis(20));
    }

    #[test]
    fn overrun_is_capped_not_queued() {
        let mut step = FixedTimestep::new(Duration::from_millis(10));
        assert_eq!(step.push(Duration::from_secs(1)), FixedTimestep::MAX_TICKS);
        assert_eq!(step.leftover(), Duration::ZERO);
    }
}

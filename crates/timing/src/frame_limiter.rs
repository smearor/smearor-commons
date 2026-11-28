//! `FrameLimiter` — throttles renders to a `FrameRate` cap.
//!
//! A software rasterizer renders on the CPU; unthrottled draw
//! callbacks can outrun the display clock and burn cycles on frames
//! nobody sees. A `FrameLimiter` is the small state machine a render
//! callback consults: [`FrameLimiter::acquire`] tells whether a new
//! frame is due under the cap and records the render instant;
//! [`FrameLimiter::invalidate`] forces the next call due (state
//! change, resize, zoom). Pairing it with a frame cache (buffer +
//! uploaded surface) is the consumer's part.
//!
//! All methods take `&self` and the limiter is `Send + Sync` — a
//! single-threaded consumer can share it through `Rc`, a compositor
//! through `Arc` across its render threads. Concurrency note: the
//! due-check and the timestamp store are not one atomic operation, so
//! racing `acquire` calls may *both* win a frame — the limiter
//! throttles cadence, it does not provide mutual exclusion.
//!
//! Leaving the rate uncapped is a consumer concern: only consult the
//! limiter when a cap is configured (`Option<FrameRate>`).

use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::time::Instant;

use crate::FrameRate;

/// Rate-cap gate for render callbacks — see the module docs.
#[derive(Debug)]
pub struct FrameLimiter {
    /// `FrameRate::as_f64().to_bits()` — atomic so `set_rate` needs no `&mut`.
    rate_bits: AtomicU64,
    /// The clock all timestamps are relative to.
    epoch: Instant,
    /// Nanos since `epoch` of the last acquired frame; `u64::MAX` until
    /// the first render or after `invalidate`.
    last_render_nanos: AtomicU64,
}

impl FrameLimiter {
    /// A limiter enforcing `rate`; the first [`Self::acquire`] is due.
    pub fn new(rate: FrameRate) -> Self {
        Self {
            rate_bits: AtomicU64::new(rate.as_f64().to_bits()),
            epoch: Instant::now(),
            last_render_nanos: AtomicU64::new(u64::MAX),
        }
    }

    /// The current cap.
    pub fn rate(&self) -> FrameRate {
        FrameRate::new(f64::from_bits(self.rate_bits.load(Ordering::Relaxed)))
    }

    /// Updates the cap; already-elapsed time counts toward the new rate.
    pub fn set_rate(&self, rate: FrameRate) {
        self.rate_bits.store(rate.as_f64().to_bits(), Ordering::Relaxed);
    }

    /// Whether a frame is due under the cap — on success the render
    /// instant is recorded and the next frame becomes due after
    /// `rate.frame_budget()`.
    pub fn acquire(&self) -> bool {
        let elapsed = self.epoch.elapsed().as_nanos() as u64;
        let last = self.last_render_nanos.load(Ordering::Relaxed);
        let budget_nanos = self.rate().frame_budget().as_nanos() as u64;
        let due = last == u64::MAX || elapsed.saturating_sub(last) >= budget_nanos;
        if due {
            self.last_render_nanos.store(elapsed, Ordering::Relaxed);
        }
        due
    }

    /// Forces the next [`Self::acquire`] due — call when the scene
    /// changed independently of time (input, resize, zoom).
    pub fn invalidate(&self) {
        self.last_render_nanos.store(u64::MAX, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::FrameLimiter;
    use crate::FrameRate;

    #[test]
    fn limiter_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<FrameLimiter>();
    }

    #[test]
    fn first_frame_is_due_then_throttles() {
        let limiter = FrameLimiter::new(FrameRate::new(120.0));
        assert!(limiter.acquire());
        assert!(!limiter.acquire(), "8 ms budget has not elapsed");
    }

    #[test]
    fn invalidate_forces_due() {
        let limiter = FrameLimiter::new(FrameRate::new(1.0));
        assert!(limiter.acquire());
        limiter.invalidate();
        assert!(limiter.acquire());
    }

    #[test]
    fn set_rate_is_atomic_friendly() {
        let limiter = FrameLimiter::new(FrameRate::new(30.0));
        limiter.set_rate(FrameRate::new(60.0));
        assert_eq!(limiter.rate(), FrameRate::new(60.0));
    }

    #[test]
    fn degenerate_rates_still_acquire() {
        for rate in [0.0, -5.0, f64::INFINITY] {
            let limiter = FrameLimiter::new(FrameRate::new(rate));
            assert!(limiter.acquire(), "rate {rate} must yield a valid budget");
        }
    }
}

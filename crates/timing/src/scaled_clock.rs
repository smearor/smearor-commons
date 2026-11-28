//! `ScaledClock` — a clock whose elapsed time can pause and scale.
//!
//! Domain time does not always equal wall time: game loops pause and
//! slow down, media pipelines scrub, replays run faster than live.
//! A `ScaledClock` banks scaled nanos while *running* and answers
//! [`ScaledClock::elapsed`] as the accumulated scaled duration —
//! `set_scale(0.5)` halves progression, `pause()` freezes it.
//!
//! All methods take `&self` — a loop can share the clock with readers
//! (UI showing scaled time) without locks. [`ScaledClock::reset`] is
//! the sole `&mut` operation: it replaces the `Instant` epoch itself.
//! As with the crate's other instruments, state updates are not one
//! atomic transaction — racing pause/elapsed reads may briefly see
//! pre- or post-bank time.

use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::Instant;

/// A pausable, scalable clock — see the module docs.
#[derive(Debug)]
pub struct ScaledClock {
    /// Wall-clock origin of `real_elapsed` and the nanos baseline.
    epoch: Instant,
    /// Scaled nanos banked up to `last_event_nanos`, as f64 bits —
    /// fractional accumulation makes f64 cheaper than nanos rounding.
    banked_bits: AtomicU64,
    /// Real nanos since `epoch` when the bank was last updated.
    last_event_nanos: AtomicU64,
    /// Time scale as f64 bits — `1.0` is real time.
    scale_bits: AtomicU64,
    /// Whether scaled time is currently accruing.
    running: AtomicBool,
}

impl ScaledClock {
    /// A running clock at scale `1.0` starting now.
    pub fn new() -> Self {
        Self {
            epoch: Instant::now(),
            banked_bits: AtomicU64::new(0.0f64.to_bits()),
            last_event_nanos: AtomicU64::new(0),
            scale_bits: AtomicU64::new(1.0f64.to_bits()),
            running: AtomicBool::new(true),
        }
    }

    /// The scaled time accumulated so far — the clock's domain time.
    pub fn elapsed(&self) -> Duration {
        Duration::from_secs_f64(self.scaled_nanos() / 1e9)
    }

    /// Wall time since the clock started or was [`Self::reset`],
    /// ignoring pauses and scale.
    pub fn real_elapsed(&self) -> Duration {
        self.epoch.elapsed()
    }

    /// The current time scale — `1.0` is real time.
    pub fn scale(&self) -> f64 {
        f64::from_bits(self.scale_bits.load(Ordering::Relaxed))
    }

    /// Whether scaled time is currently accruing.
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    /// Freezes the scaled time; `elapsed` stays constant until
    /// [`Self::resume`]. No-op when already paused.
    pub fn pause(&self) {
        if !self.running.load(Ordering::Relaxed) {
            return;
        }
        // Bank the pending delta before stopping accrual.
        self.banked_bits.store(self.scaled_nanos().to_bits(), Ordering::Relaxed);
        self.running.store(false, Ordering::Relaxed);
    }

    /// Resumes accrual at the current scale. No-op when running.
    pub fn resume(&self) {
        self.last_event_nanos.store(self.epoch.elapsed().as_nanos() as u64, Ordering::Relaxed);
        self.running.store(true, Ordering::Relaxed);
    }

    /// Sets the time scale — the pending delta is banked at the old
    /// scale first. `0.0` freezes accrual without `pause` (the clock
    /// still reports `is_running`), negative scales rewind `elapsed`.
    pub fn set_scale(&self, scale: f64) {
        self.banked_bits.store(self.scaled_nanos().to_bits(), Ordering::Relaxed);
        self.last_event_nanos.store(self.epoch.elapsed().as_nanos() as u64, Ordering::Relaxed);
        self.scale_bits.store(scale.to_bits(), Ordering::Relaxed);
    }

    /// Restarts the clock: zeroed scaled time, scale `1.0`, running.
    pub fn reset(&mut self) {
        self.epoch = Instant::now();
        self.banked_bits.store(0.0f64.to_bits(), Ordering::Relaxed);
        self.last_event_nanos.store(0, Ordering::Relaxed);
        self.scale_bits.store(1.0f64.to_bits(), Ordering::Relaxed);
        self.running.store(true, Ordering::Relaxed);
    }

    /// Scaled nanos accumulated so far — banked plus, while running,
    /// the real delta since the last event times the scale.
    fn scaled_nanos(&self) -> f64 {
        let banked = f64::from_bits(self.banked_bits.load(Ordering::Relaxed));
        if !self.running.load(Ordering::Relaxed) {
            return banked;
        }
        let real_nanos = self.epoch.elapsed().as_nanos() as u64;
        let gained = real_nanos.saturating_sub(self.last_event_nanos.load(Ordering::Relaxed)) as f64 * self.scale();
        banked + gained
    }
}

impl Default for ScaledClock {
    /// A running clock at scale `1.0` — same as [`ScaledClock::new`].
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::ScaledClock;
    use std::time::Duration;

    #[test]
    fn clock_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<ScaledClock>();
    }

    #[test]
    fn runs_at_real_time_by_default() {
        let clock = ScaledClock::new();
        assert_eq!(clock.scale(), 1.0);
        assert!(clock.is_running());
        std::thread::sleep(Duration::from_millis(5));
        assert!(clock.elapsed() > Duration::ZERO);
    }

    #[test]
    fn pause_freezes_scaled_time() {
        let clock = ScaledClock::new();
        clock.pause();
        let frozen = clock.elapsed();
        std::thread::sleep(Duration::from_millis(5));
        assert_eq!(clock.elapsed(), frozen, "paused time does not accrue");
        assert!(clock.real_elapsed() > frozen, "wall time still accrues");
        clock.resume();
        std::thread::sleep(Duration::from_millis(5));
        assert!(clock.elapsed() > frozen);
    }

    #[test]
    fn scale_changes_accrual_rate() {
        let clock = ScaledClock::new();
        clock.set_scale(0.0);
        let frozen = clock.elapsed();
        std::thread::sleep(Duration::from_millis(5));
        assert_eq!(clock.elapsed(), frozen, "scale 0 freezes without pause");
        assert!(clock.is_running());
        clock.set_scale(1000.0);
        std::thread::sleep(Duration::from_millis(2));
        assert!(clock.elapsed() > Duration::from_millis(500), "1000x accrues seconds per millisecond");
    }

    #[test]
    fn reset_restores() {
        let mut clock = ScaledClock::new();
        clock.set_scale(2.0);
        clock.pause();
        clock.reset();
        assert_eq!(clock.scale(), 1.0);
        assert!(clock.is_running());
        assert!(clock.elapsed() < Duration::from_secs(1));
    }
}

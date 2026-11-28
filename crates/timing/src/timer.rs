//! `Timer` — a single `Instant` deadline with progress reporting.
//!
//! The recurring "fire once after `d`" primitive: cooldowns and
//! respawn waits in game loops, debounces and delayed actions in UI
//! code (an `Option<Timer>` doubles as the cancellable variant —
//! `None` is the cancelled state).
//!
//! [`Timer::is_expired`] and [`Timer::remaining`] answer the gate
//! questions; [`Timer::progress`] yields the elapsed fraction for
//! cooldown indicators. All methods take `&self` — a timer can be
//! shared behind `Rc`/`Arc` like the rest of the crate.

use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::Instant;

/// A one-shot deadline `Duration` into the future — see the module docs.
#[derive(Debug)]
pub struct Timer {
    /// The clock all timestamps are relative to.
    epoch: Instant,
    /// Nanos since `epoch` at which the timer expires.
    deadline_nanos: AtomicU64,
    /// The configured duration — the denominator of `progress`.
    duration_nanos: AtomicU64,
}

impl Timer {
    /// A timer expiring `duration` from now.
    pub fn new(duration: Duration) -> Self {
        Self {
            epoch: Instant::now(),
            deadline_nanos: AtomicU64::new(duration.as_nanos() as u64),
            duration_nanos: AtomicU64::new(duration.as_nanos() as u64),
        }
    }

    /// The configured duration — what `new` or the last `restart` set.
    pub fn duration(&self) -> Duration {
        Duration::from_nanos(self.duration_nanos.load(Ordering::Relaxed))
    }

    /// Whether the deadline has passed.
    pub fn is_expired(&self) -> bool {
        self.remaining_nanos() == 0
    }

    /// Time left until expiry; `Duration::ZERO` once expired.
    pub fn remaining(&self) -> Duration {
        Duration::from_nanos(self.remaining_nanos())
    }

    /// The elapsed fraction `0.0..=1.0` — `1.0` once expired; a
    /// zero-duration timer reports `1.0` immediately.
    pub fn progress(&self) -> f64 {
        let duration = self.duration_nanos.load(Ordering::Relaxed);
        if duration == 0 {
            return 1.0;
        }
        let elapsed_nanos = duration.saturating_sub(self.remaining_nanos());
        (elapsed_nanos as f64 / duration as f64).clamp(0.0, 1.0)
    }

    /// Resets the deadline to `duration` from now.
    pub fn restart(&self, duration: Duration) {
        self.deadline_nanos
            .store(self.epoch.elapsed().as_nanos() as u64 + duration.as_nanos() as u64, Ordering::Relaxed);
        self.duration_nanos.store(duration.as_nanos() as u64, Ordering::Relaxed);
    }

    /// Nanos until expiry, saturating at 0.
    fn remaining_nanos(&self) -> u64 {
        self.deadline_nanos
            .load(Ordering::Relaxed)
            .saturating_sub(self.epoch.elapsed().as_nanos() as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::Timer;
    use std::time::Duration;

    #[test]
    fn timer_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Timer>();
    }

    #[test]
    fn fresh_timer_is_pending() {
        let timer = Timer::new(Duration::from_secs(60));
        assert!(!timer.is_expired());
        assert!(timer.remaining() > Duration::from_secs(59));
        assert_eq!(timer.duration(), Duration::from_secs(60));
    }

    #[test]
    fn zero_duration_expires() {
        let timer = Timer::new(Duration::ZERO);
        assert!(timer.is_expired());
        assert_eq!(timer.progress(), 1.0);
    }

    #[test]
    fn progress_tracks_elapsed() {
        let timer = Timer::new(Duration::from_millis(100));
        let progress = timer.progress();
        assert!((0.0..1.0).contains(&progress), "mid-run progress {progress}");
    }

    #[test]
    fn restart_replaces_the_deadline() {
        let timer = Timer::new(Duration::ZERO);
        assert!(timer.is_expired());
        timer.restart(Duration::from_secs(60));
        assert!(!timer.is_expired());
        assert_eq!(timer.duration(), Duration::from_secs(60));
    }
}

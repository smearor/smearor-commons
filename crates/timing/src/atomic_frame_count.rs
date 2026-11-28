//! `AtomicFrameCount` — a thread-shareable [`crate::FrameCount`].

use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

use crate::FrameCount;

/// An atomically updatable `FrameCount` — the shared counter inside
/// [`crate::FrameMeter`] and for consumers passing tallies between
/// threads (a render thread increments, a metrics thread reads).
#[derive(Debug, Default)]
pub struct AtomicFrameCount(AtomicU64);

impl AtomicFrameCount {
    /// A counter at zero.
    pub const fn new() -> Self {
        Self(AtomicU64::new(0))
    }

    /// The current count.
    pub fn get(&self) -> FrameCount {
        FrameCount::new(self.0.load(Ordering::Relaxed))
    }

    /// Adds `n` frames and returns the new count.
    pub fn add(&self, n: u64) -> FrameCount {
        FrameCount::new(self.0.fetch_add(n, Ordering::Relaxed) + n)
    }

    /// Replaces the count.
    pub fn set(&self, count: FrameCount) {
        self.0.store(count.as_u64(), Ordering::Relaxed);
    }
}

//! `FrameStats` — the snapshot [`crate::FrameMeter::stats`] returns.

use std::time::Duration;

use crate::FrameCount;

/// A snapshot of `FrameMeter`'s frame-time track — what
/// [`crate::FrameMeter::record_frame_time`] accumulated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameStats {
    /// Frame times sampled so far.
    pub samples: FrameCount,
    /// Mean frame time across all samples.
    pub mean: Duration,
    /// Worst single frame time.
    pub max: Duration,
    /// EMA-smoothed frame time — the current estimate, robust to
    /// outliers; `Duration::ZERO` before the first sample.
    pub smoothed: Duration,
    /// Frames exceeding the [`crate::FrameMeter::set_target`] budget —
    /// the jank count.
    pub overruns: FrameCount,
}

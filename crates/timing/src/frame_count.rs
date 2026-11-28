//! `FrameCount` — the monotonic frame-tally newtype.
//!
//! Counters have no unit confusion like seconds/milliseconds do, but
//! a wrapped count still distinguishes *frames* from any other u64
//! quantity at the signature level — a `FrameMeter` reports
//! `FrameCount`s, and consumer-side tallies (compositor counters,
//! engine metrics) map their own newtypes through `as_u64`.

use serde::Deserialize;
use serde::Serialize;

/// A number of frames — see the module docs.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(transparent)]
pub struct FrameCount(pub u64);

impl FrameCount {
    /// A count of `n` frames.
    pub const fn new(n: u64) -> Self {
        Self(n)
    }

    /// The count as a plain number.
    pub const fn as_u64(self) -> u64 {
        self.0
    }
}

impl From<u64> for FrameCount {
    /// `FrameCount::new`.
    fn from(n: u64) -> Self {
        Self(n)
    }
}

impl From<FrameCount> for u64 {
    /// `FrameCount::as_u64`.
    fn from(count: FrameCount) -> Self {
        count.as_u64()
    }
}

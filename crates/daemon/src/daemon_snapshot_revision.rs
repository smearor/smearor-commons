use serde::Deserialize;
use serde::Serialize;
use std::fmt::Display;

/// Monotonic publication counter of a [`crate::DaemonSnapshot`].
///
/// Bumped on every published change — watchers and clients use it to
/// detect staleness and missed updates (e.g. after a broadcast lag).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "zbus", derive(zvariant::Type))]
#[must_use]
#[serde(transparent)]
pub struct DaemonSnapshotRevision(u64);

// `u64` scalar for `revision` fields on interface-facing snapshot
// objects - the wire shape stays a plain integer.
#[cfg(feature = "async-graphql")]
async_graphql::scalar!(DaemonSnapshotRevision);

impl DaemonSnapshotRevision {
    /// The initial revision before the first publication.
    pub const ZERO: Self = Self(0);

    /// Wraps a raw counter value.
    pub const fn new(revision: u64) -> Self {
        Self(revision)
    }

    /// The counter as a plain number.
    pub const fn raw(self) -> u64 {
        self.0
    }

    /// The next revision — saturating, never wraps.
    pub const fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

impl From<u64> for DaemonSnapshotRevision {
    /// [`DaemonSnapshotRevision::new`].
    fn from(revision: u64) -> Self {
        Self::new(revision)
    }
}

impl From<DaemonSnapshotRevision> for u64 {
    /// [`DaemonSnapshotRevision::raw`].
    fn from(revision: DaemonSnapshotRevision) -> Self {
        revision.raw()
    }
}

impl Display for DaemonSnapshotRevision {
    /// The raw counter.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_is_monotonic_and_saturating() {
        let revision = DaemonSnapshotRevision::ZERO.next().next();
        assert_eq!(revision.raw(), 2);
        assert_eq!(DaemonSnapshotRevision::new(u64::MAX).next(), DaemonSnapshotRevision::new(u64::MAX));
    }
}

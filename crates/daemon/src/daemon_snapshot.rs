use crate::DaemonSnapshotRevision;
use serde::Deserialize;
use serde::Serialize;

/// Point-in-time snapshot published on a [`crate::RuntimeHub`]'s `watch`
/// channel — the domain state `T` plus its monotonic [`DaemonSnapshotRevision`].
///
/// Interfaces read `snapshot()` for query-style requests without
/// replaying the event stream; `revision` lets them detect staleness
/// and missed updates. Domains alias it:
///
/// ```ignore
/// pub type EngineSnapshot = DaemonSnapshot<Vec<ProcessInfo>>;
/// ```
///
/// The runtime publishes with
/// [`RuntimeHub::publish_state`](crate::RuntimeHub::publish_state),
/// which bumps the revision — domains pass the state, the hub counts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DaemonSnapshot<T> {
    /// The domain state at publication time.
    pub state: T,
    /// Monotonically increasing publication counter, bumped by the
    /// hub on every published change.
    pub revision: DaemonSnapshotRevision,
}

impl<T: Default> Default for DaemonSnapshot<T> {
    /// An empty snapshot at [`DaemonSnapshotRevision::ZERO`].
    fn default() -> Self {
        Self {
            state: T::default(),
            revision: DaemonSnapshotRevision::ZERO,
        }
    }
}

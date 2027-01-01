//! `SnapshotDiff` - the `watch`-channel half of a daemon's
//! forwarding loop: diff two successive snapshots and emit
//! `PropertiesChanged` (plus contract-specific signals) for the
//! fields that moved.

use std::future::Future;
use std::future::pending;

use tokio::sync::broadcast::Receiver;
use tokio::sync::watch;
use tracing::info;
use zbus::object_server::SignalEmitter;

use crate::EventSink;
use crate::forward_event::forward_event;

/// Diffs successive snapshots for the `watch`-channel arm of
/// [`SnapshotDiff::run_with_snapshots`]. Implement on the same sink
/// as [`EventSink`] when the daemon mirrors runtime state as D-Bus
/// properties; daemons without property surfaces leave it
/// unimplemented and use [`EventSink::run`].
pub trait SnapshotDiff: EventSink {
    /// The snapshot type the runtime's `watch` channel carries -
    /// `watch::Receiver` is `Send` only when it is `Clone + Send +
    /// Sync`.
    type Snapshot: Clone + Send + Sync;

    /// Emits property-change signals for every field that moved
    /// between `previous` and `next`. Best-effort fan-out: the
    /// generated `<property>_changed` emitters resolve live state,
    /// so individual failures are the implementation's to log, not
    /// the driver's.
    fn emit_properties_changed(&self, emitter: &SignalEmitter<'_>, previous: &Self::Snapshot, next: &Self::Snapshot) -> impl Future<Output = ()> + Send;

    /// Forwards `events` to D-Bus signals via `emit`/`lagged` and
    /// diffs `snapshots` into property-change signals until either
    /// stream closes, then pends forever so methods stay callable
    /// while the daemon lives.
    ///
    /// The current snapshot seeds `previous`, so a change already
    /// visible before the loop starts is not re-reported.
    fn run_with_snapshots(
        &self,
        mut events: Receiver<Self::Event>,
        mut snapshots: watch::Receiver<Self::Snapshot>,
        emitter: SignalEmitter<'_>,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send {
        async move {
            let mut previous = snapshots.borrow_and_update().clone();
            loop {
                tokio::select! {
                    received = events.recv() => {
                        if !forward_event(self, &emitter, received).await {
                            break;
                        }
                    }
                    changed = snapshots.changed() => {
                        if changed.is_err() {
                            info!("snapshot stream closed, stopping D-Bus signals");
                            break;
                        }
                        let next = snapshots.borrow().clone();
                        self.emit_properties_changed(&emitter, &previous, &next).await;
                        previous = next;
                    }
                }
            }
            pending().await
        }
    }
}

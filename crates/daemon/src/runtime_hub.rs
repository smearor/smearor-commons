use crate::DaemonSnapshot;
use crate::DaemonSnapshotRevision;
use crate::RuntimeHandle;
use tokio::sync::broadcast;
use tokio::sync::mpsc;
use tokio::sync::mpsc::error::TryRecvError;
use tokio::sync::watch;

/// Default capacity of the broadcast domain-event channel.
///
/// Lagging receivers drop the oldest events (`RecvError::Lagged`); a
/// full channel never blocks the engine loop.
pub const DEFAULT_EVENT_CHANNEL_CAPACITY: usize = 256;

/// Default capacity of the control command channel back to the
/// engine loop.
pub const DEFAULT_COMMAND_CHANNEL_CAPACITY: usize = 64;

/// The runtime-side half of the engine hub channel trio - the domain
/// runtime owns it and publishes through it.
///
/// Paired with [`RuntimeHandle`] via [`RuntimeHub::new`]; the handle is
/// cloneable and handed to interface servers (GraphQL, D-Bus, MCP),
/// embedded consumers or test code. `E` is the domain event type,
/// `S` the published snapshot, `C` the control command.
pub struct RuntimeHub<E, S, C> {
    /// Broadcast channel for domain events; lagging receivers lose the
    /// oldest events.
    pub events: broadcast::Sender<E>,
    /// Watch channel carrying the latest snapshot for query-style
    /// interface requests.
    pub snapshot: watch::Sender<S>,
    /// Receiving half of the control channel - the engine loop drains
    /// it once per iteration.
    pub commands: mpsc::Receiver<C>,
}

impl<E: Clone, S, C> RuntimeHub<E, S, C> {
    /// Creates the channel pair with [`DEFAULT_EVENT_CHANNEL_CAPACITY`]
    /// and [`DEFAULT_COMMAND_CHANNEL_CAPACITY`]; `initial` seeds the
    /// snapshot watch.
    pub fn new(initial: S) -> (Self, RuntimeHandle<E, S, C>) {
        Self::with_capacities(DEFAULT_EVENT_CHANNEL_CAPACITY, DEFAULT_COMMAND_CHANNEL_CAPACITY, initial)
    }

    /// Creates the channel pair with explicit capacities.
    pub fn with_capacities(event_capacity: usize, command_capacity: usize, initial: S) -> (Self, RuntimeHandle<E, S, C>) {
        let (events, _) = broadcast::channel(event_capacity);
        let (snapshot, snapshot_receiver) = watch::channel(initial);
        let (commands, command_receiver) = mpsc::channel(command_capacity);
        let hub = Self {
            events: events.clone(),
            snapshot,
            commands: command_receiver,
        };
        (hub, RuntimeHandle::new(events, snapshot_receiver, commands))
    }

    /// Publishes a domain event to all subscribers; returns the number
    /// of receivers that got it (`0` when nobody listens - not an
    /// error, subscribers may attach later).
    pub fn publish_event(&self, event: E) -> usize {
        self.events.send(event).unwrap_or(0)
    }

    /// Publishes a snapshot update to all watchers.
    pub fn publish_snapshot(&self, snapshot: S) {
        let _ = self.snapshot.send(snapshot);
    }

    /// Polls the control channel without blocking - the engine loop's
    /// per-iteration drain.
    pub fn try_recv_command(&mut self) -> Result<C, TryRecvError> {
        self.commands.try_recv()
    }
}

impl<E: Clone, T, C> RuntimeHub<E, DaemonSnapshot<T>, C> {
    /// Creates the channel pair with `initial` as the first published
    /// state at [`DaemonSnapshotRevision::ZERO`] - the
    /// `DaemonSnapshot` counterpart of [`RuntimeHub::new`]; defaults
    /// to [`DEFAULT_EVENT_CHANNEL_CAPACITY`] and
    /// [`DEFAULT_COMMAND_CHANNEL_CAPACITY`].
    pub fn new_with_state(initial: T) -> (Self, RuntimeHandle<E, DaemonSnapshot<T>, C>) {
        Self::with_state_capacities(DEFAULT_EVENT_CHANNEL_CAPACITY, DEFAULT_COMMAND_CHANNEL_CAPACITY, initial)
    }

    /// [`RuntimeHub::new_with_state`] with explicit capacities.
    pub fn with_state_capacities(event_capacity: usize, command_capacity: usize, initial: T) -> (Self, RuntimeHandle<E, DaemonSnapshot<T>, C>) {
        Self::with_capacities(
            event_capacity,
            command_capacity,
            DaemonSnapshot {
                state: initial,
                revision: DaemonSnapshotRevision::ZERO,
            },
        )
    }

    /// Publishes `state` with the next [`crate::DaemonSnapshotRevision`] -
    /// the hub owns the counter, domains pass the state.
    pub fn publish_state(&self, state: T) {
        let revision = self.snapshot.borrow().revision.next();
        self.publish_snapshot(DaemonSnapshot { state, revision });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DaemonSnapshot;
    use crate::DaemonSnapshotRevision;

    #[tokio::test]
    async fn new_with_state_seeds_revision_zero_and_publish_state_bumps() {
        let (hub, handle) = RuntimeHub::<String, DaemonSnapshot<Vec<u8>>, String>::new_with_state(vec![1]);
        assert_eq!(handle.snapshot().revision, DaemonSnapshotRevision::ZERO);
        hub.publish_state(vec![1, 2]);
        let snapshot = handle.snapshot();
        assert_eq!(snapshot.revision.raw(), 1);
        assert_eq!(snapshot.state, vec![1, 2]);
        hub.publish_state(vec![]);
        assert_eq!(handle.snapshot().revision.raw(), 2);
    }
}

/// Result of a confirmed command: the matching event plus the first
/// snapshot reflecting its effect.
///
/// A runtime publishes events before the snapshot watch flips, so
/// [`RuntimeHandle::send_confirmed`](crate::RuntimeHandle::send_confirmed)
/// waits for both: the event is the confirmation, the snapshot is
/// guaranteed post-mutation state.
#[derive(Debug, Clone)]
pub struct Confirmed<E, S> {
    /// The broadcast event that confirmed the command.
    pub event: E,
    /// The snapshot published right after the confirming event.
    pub snapshot: S,
}

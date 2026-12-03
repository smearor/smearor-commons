use std::convert::Infallible;
use std::time::Duration;
use thiserror::Error;

/// Failure of
/// [`RuntimeHandle::send_confirmed`](crate::RuntimeHandle::send_confirmed)
/// or its acknowledged variant.
///
/// `R` is the runtime's rejection type when the command channel carries
/// [`CommandEnvelope`](crate::CommandEnvelope)s - for plain command
/// channels it stays [`Infallible`], so `Rejected` is uninhabited.
#[derive(Debug, Error)]
pub enum DispatchError<R = Infallible> {
    /// The command channel is closed - the runtime is not running.
    #[error("command channel closed: runtime is not running")]
    ChannelClosed,
    /// The runtime applied the command but rejected it.
    #[error("command rejected: {0}")]
    Rejected(R),
    /// The event broadcast ended before a confirming event arrived.
    #[error("event channel closed before confirmation")]
    EventClosed,
    /// No confirming event arrived within the confirm window - the
    /// engine most likely rejected the command silently.
    #[error("command produced no confirming event within {0:?} - likely rejected by the engine")]
    Timeout(Duration),
}

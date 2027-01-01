//! `EventSink` - the D-Bus signal vocabulary every daemon's
//! forwarding loop speaks: `emit` maps one broadcast domain event
//! onto its signals, `lagged` optionally reports skipped events,
//! `run` drives the shared `recv`/`Lagged`/`Closed` shell.

use std::fmt::Display;
use std::future::Future;
use std::future::pending;

use tokio::sync::broadcast::Receiver;
use zbus::object_server::SignalEmitter;

use crate::forward_event::forward_event;

/// A daemon's domain-event-to-signal mapping. Implement on the
/// service type (or a thin sink holding it) in each daemon's D-Bus
/// crate; the default [`EventSink::run`] forwards the broadcast
/// channel around it and pends once it closes so the object
/// server's methods stay callable while the daemon lives.
pub trait EventSink: Sync {
    /// The broadcast domain event type - `broadcast::Receiver`
    /// requires `Clone`, the driver's `select!` requires `Send`.
    type Event: Clone + Send;

    /// Signal-emission error type - the driver logs it, the
    /// forwarder keeps running.
    type Error: Display;

    /// Emits the signals for one domain event. Event kinds without
    /// a dedicated signal return `Ok(())` - their effect reaches
    /// subscribers through `PropertiesChanged` or the next snapshot
    /// diff.
    fn emit(&self, emitter: &SignalEmitter<'_>, event: &Self::Event) -> impl Future<Output = Result<(), Self::Error>> + Send;

    /// Emits a synthetic "events were skipped" signal after the
    /// broadcast channel dropped `skipped` events faster than the
    /// forwarder consumed them. Default: no dedicated signal - the
    /// driver's `warn!` still records the lag.
    fn lagged(&self, _emitter: &SignalEmitter<'_>, _skipped: u64) -> impl Future<Output = Result<(), Self::Error>> + Send {
        async { Ok(()) }
    }

    /// Forwards `events` to D-Bus signals via `emit`/`lagged` until
    /// the broadcast channel closes, then pends forever. Override
    /// for a bespoke loop shape (a second source beyond
    /// [`SnapshotDiff`]'s `watch` arm, shutdown wiring, ...).
    ///
    /// The `Result` is never produced - the pending tail keeps the
    /// signature symmetric with the `serve` functions that await it.
    fn run(&self, mut events: Receiver<Self::Event>, emitter: SignalEmitter<'_>) -> impl Future<Output = Result<(), Self::Error>> + Send {
        async move {
            loop {
                if !forward_event(self, &emitter, events.recv().await).await {
                    break;
                }
            }
            pending().await
        }
    }
}

//! `forward_event` - the shared event-arm handling of
//! [`crate::run_event_loop`] and [`crate::run_snapshot_event_loop`]:
//! `Ok` drives [`EventSink::emit`], `Lagged` warns and drives
//! [`EventSink::lagged`], `Closed` ends the loop.

use tokio::sync::broadcast::error::RecvError;
use tracing::info;
use tracing::warn;
use zbus::object_server::SignalEmitter;

use crate::EventSink;

/// Handles one broadcast receive result; `false` means the channel
/// closed and the driver should break its loop.
pub(crate) async fn forward_event<S: EventSink + ?Sized>(sink: &S, emitter: &SignalEmitter<'_>, received: Result<S::Event, RecvError>) -> bool {
    match received {
        Ok(event) => {
            if let Err(error) = sink.emit(emitter, &event).await {
                warn!(%error, "failed to emit D-Bus signal");
            }
            true
        }
        Err(RecvError::Lagged(skipped)) => {
            warn!(skipped, "event receiver lagged");
            if let Err(error) = sink.lagged(emitter, skipped).await {
                warn!(%error, "failed to emit lagged signal");
            }
            true
        }
        Err(RecvError::Closed) => {
            info!("event stream closed, stopping D-Bus signals");
            false
        }
    }
}

use glib::SignalHandlerId;
use glib::WeakRef;
use glib::prelude::*;

/// A `notify` connection armed by
/// [`SignalForwarding::watch`](crate::glib_forward::SignalForwarding::watch).
///
/// Holds the source weakly so the connection cannot keep the object
/// alive; [`NotifyConnection::disconnect`] detaches the handler during
/// service teardown.
#[derive(Debug)]
pub struct NotifyConnection {
    /// Object carrying the properties; weak so the connection does not
    /// keep the source alive.
    source: WeakRef<glib::Object>,
    /// The `notify` handler; `Option` so `disconnect` can take it.
    handler: Option<SignalHandlerId>,
}

impl NotifyConnection {
    /// The armed connection on `source`.
    pub(crate) fn new(source: &glib::Object, handler: SignalHandlerId) -> Self {
        Self {
            source: source.downgrade(),
            handler: Some(handler),
        }
    }

    /// Detaches the handler from its source; a no-op once the source is
    /// gone.
    pub fn disconnect(&mut self) {
        if let (Some(source), Some(handler)) = (self.source.upgrade(), self.handler.take()) {
            source.disconnect(handler);
        }
    }
}

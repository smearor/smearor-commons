use glib::SignalHandlerId;
use glib::WeakRef;
use glib::prelude::*;
use std::fmt;

/// A change-source connection armed by
/// [`SignalForwarding`](crate::glib_forward::SignalForwarding).
///
/// Two shapes share one drop semantics: a `notify` handler on a GObject
/// ([`Self::Notify`]) and a backend `watch`'s drop-guard
/// ([`Self::Custom`]). [`WatchGuard::disconnect`] detaches either
/// during service teardown; dropping without disconnecting is safe -
/// GObject sources are held weakly and backend guards are inert once
/// their backend is gone.
pub struct WatchGuard(GuardKind);

enum GuardKind {
    /// A `notify` connection on a GObject source.
    Notify {
        /// Object carrying the properties; weak so the connection does
        /// not keep the source alive.
        source: WeakRef<glib::Object>,
        /// The `notify` handler; `Option` so `disconnect` can take it.
        handler: Option<SignalHandlerId>,
    },
    /// A non-GObject source's disconnect guard.
    Custom(Option<Box<dyn FnOnce()>>),
}

impl WatchGuard {
    /// The armed `notify` connection on `source`.
    pub(crate) fn notify(source: &glib::Object, handler: SignalHandlerId) -> Self {
        Self(GuardKind::Notify {
            source: source.downgrade(),
            handler: Some(handler),
        })
    }

    /// A non-GObject source's drop-guard - e.g. the `FnOnce` a backend's
    /// `watch` returned.
    pub fn custom(disconnect: Box<dyn FnOnce()>) -> Self {
        Self(GuardKind::Custom(Some(disconnect)))
    }

    /// Detaches the source connection; a no-op once the source is gone
    /// or the guard already ran.
    pub fn disconnect(&mut self) {
        match &mut self.0 {
            GuardKind::Notify { source, handler } => {
                if let (Some(source), Some(handler)) = (source.upgrade(), handler.take()) {
                    source.disconnect(handler);
                }
            }
            GuardKind::Custom(disconnect) => {
                if let Some(disconnect) = disconnect.take() {
                    disconnect();
                }
            }
        }
    }
}

impl fmt::Debug for WatchGuard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match &self.0 {
            GuardKind::Notify { .. } => "Notify",
            GuardKind::Custom(_) => "Custom",
        };
        f.debug_tuple("WatchGuard").field(&kind).finish()
    }
}

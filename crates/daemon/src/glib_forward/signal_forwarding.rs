use gio::DBusConnection;
use glib::prelude::*;

use crate::glib_forward::ForwardState;
use crate::glib_forward::GlibContract;
use crate::glib_forward::NotifyConnection;

/// A daemon's `notify` wiring: the debounced [`ForwardState`] plus one
/// [`NotifyConnection`] per watched source object.
///
/// The common single-source case is [`SignalForwarding::watching`];
/// contracts spanning several objects (e.g. a widget and its layout
/// manager) construct via [`SignalForwarding::new`] and [`Self::watch`]
/// each source with a property filter.
///
/// [`SignalForwarding::disconnect`] detaches every connection and
/// cancels a pending emission.
#[derive(Debug)]
pub struct SignalForwarding<W, P>
where
    W: IsA<glib::Object>,
    P: GlibContract<W> + 'static,
{
    /// The debounced emission state - the changed set, the pending
    /// timer and the connection.
    state: ForwardState<W, P>,
    /// Armed `notify` connections, one per watched source.
    connections: Vec<NotifyConnection>,
}

impl<W, P> SignalForwarding<W, P>
where
    W: IsA<glib::Object>,
    P: GlibContract<W> + 'static,
{
    /// A forwarding without notify sources; [`Self::watch`] arms them.
    pub fn new(connection: &DBusConnection, source: &W) -> Self {
        Self {
            state: ForwardState::new(connection, source),
            connections: Vec::new(),
        }
    }

    /// [`Self::new`] plus `notify` on `source` accepting every contract
    /// property - the common single-source case.
    pub fn watching(connection: &DBusConnection, source: &W) -> Self {
        let mut forwarding = Self::new(connection, source);
        forwarding.watch(source, |_| true);
        forwarding
    }

    /// Arms `notify` on `object`: every pspec mapping to a contract
    /// property via [`GlibContract::from_pspec_name`] and passing
    /// `include` records a change.
    pub fn watch<O: IsA<glib::Object>>(&mut self, object: &O, include: impl Fn(&P) -> bool + 'static) {
        self.connections.push(self.state.watch(object, include));
    }

    /// The underlying debounced emission state.
    pub fn state(&self) -> &ForwardState<W, P> {
        &self.state
    }

    /// Detaches every notify connection and cancels a pending debounced
    /// emission.
    pub fn disconnect(&mut self) {
        self.state.cancel_pending();
        for connection in &mut self.connections {
            connection.disconnect();
        }
        self.connections.clear();
    }
}

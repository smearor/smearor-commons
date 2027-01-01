use gio::DBusConnection;
use glib::WeakRef;
use glib::prelude::*;
use smearor_commons_contract::PspecName;

use crate::glib_forward::Contract;
use crate::glib_forward::ContractSource;
use crate::glib_forward::ForwardState;
use crate::glib_forward::GlibContract;
use crate::glib_forward::WatchGuard;

/// A daemon's change forwarding: the debounced [`ForwardState`] plus
/// one [`WatchGuard`] per armed change source.
///
/// Sources come in two shapes: GObject properties via
/// [`SignalForwarding::watch`] (one guard per watched object) and
/// non-GObject backends via [`SignalForwarding::watch_fn`], which
/// feeds a pspec-name sink to the backend's own `watch`. The common
/// single-GObject case is [`SignalForwarding::watching`].
///
/// [`SignalForwarding::disconnect`] detaches every connection and
/// cancels a pending emission.
#[derive(Debug)]
pub struct SignalForwarding<S, P>
where
    S: ContractSource<P> + Clone + 'static,
    P: Contract,
{
    /// The debounced emission state - the changed set, the pending
    /// timer and the connection.
    state: ForwardState<S, P>,
    /// Armed change-source guards.
    connections: Vec<WatchGuard>,
}

impl<S, P> SignalForwarding<S, P>
where
    S: ContractSource<P> + Clone + 'static,
    P: Contract,
{
    /// A forwarding without armed sources; [`Self::watch`] /
    /// [`Self::watch_fn`] attach them. Signals emit from
    /// `P::OBJECT_PATH`.
    pub fn new(connection: &DBusConnection, source: S) -> Self {
        Self::new_at(connection, source, P::OBJECT_PATH)
    }

    /// Like [`Self::new`], but signals are emitted from `object_path`
    /// instead of `P::OBJECT_PATH` - the instance-endpoint variant a
    /// service registers via `register_backend_at`.
    pub fn new_at(connection: &DBusConnection, source: S, object_path: &str) -> Self {
        Self {
            state: ForwardState::new_at(connection, source, object_path),
            connections: Vec::new(),
        }
    }

    /// Arms `notify` on `object`: every pspec mapping to a contract
    /// property via [`Contract::from_pspec_name`] and passing `include`
    /// records a change.
    pub fn watch<O: IsA<glib::Object>>(&mut self, object: &O, include: impl Fn(&P) -> bool + 'static) {
        self.connections.push(self.state.watch(object, include));
    }

    /// Arms a non-GObject change source: `arm` receives the pspec-name
    /// sink to feed to the source's `watch`; a returned drop-guard is
    /// stored alongside the notify connections.
    ///
    /// `forwarding.watch_fn(|cb| backend.watch(cb), |_| true)` is the
    /// backend path of a `*Backend`-served contract.
    pub fn watch_fn(&mut self, arm: impl FnOnce(Box<dyn Fn(PspecName<'static>)>) -> Option<Box<dyn FnOnce()>>, include: impl Fn(&P) -> bool + 'static) {
        if let Some(guard) = arm(Box::new(self.state.pspec_sink(include))) {
            self.connections.push(WatchGuard::custom(guard));
        }
    }

    /// The underlying debounced emission state.
    pub fn state(&self) -> &ForwardState<S, P> {
        &self.state
    }

    /// Detaches every connection and cancels a pending debounced
    /// emission.
    pub fn disconnect(&mut self) {
        self.state.cancel_pending();
        for connection in &mut self.connections {
            connection.disconnect();
        }
        self.connections.clear();
    }
}

impl<W, P> SignalForwarding<WeakRef<W>, P>
where
    W: IsA<glib::Object>,
    P: GlibContract<W>,
{
    /// A forwarding reading values from `source`, with `notify` armed
    /// on it accepting every contract property - the common
    /// single-source GObject case.
    pub fn watching(connection: &DBusConnection, source: &W) -> Self {
        let mut forwarding = Self::new(connection, source.downgrade());
        forwarding.watch(source, |_| true);
        forwarding
    }
}

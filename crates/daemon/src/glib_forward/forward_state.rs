use std::cell::RefCell;
use std::marker::PhantomData;
use std::rc::Rc;
use std::time::Duration;

use gio::DBusConnection;
use glib::ControlFlow;
use glib::SourceId;
use glib::prelude::*;
use glib::timeout_add_local;
use smearor_commons_contract::PspecName;
use smearor_commons_contract::well_known::PROPERTIES_INTERFACE;
use smearor_commons_contract::well_known::SIGNAL_PROPERTIES_CHANGED;
use tracing::warn;

use crate::glib_forward::ChangedProperties;
use crate::glib_forward::Contract;
use crate::glib_forward::ContractSource;
use crate::glib_forward::WatchGuard;

/// How long a property has to stay unchanged before `PropertiesChanged`
/// (and any contract-specific extra signals) are emitted. Per-frame
/// notifications - gesture drags, animations, map-building bursts -
/// collapse into a single settled emission.
pub const SIGNAL_SETTLE_DELAY: Duration = Duration::from_millis(200);

/// Shared state carried into change-source callbacks: records changed
/// contract properties and (re)arms the debounced emission.
///
/// Constructed empty by the daemon's signal-forwarding wiring; every
/// reported change calls [`ForwardState::mark_changed`], and once the
/// settle window elapses [`ForwardState::emit_changed`] fires each
/// [`Contract::extra_signals`] entry plus a single `PropertiesChanged`
/// carrying the accumulated map. `S` is the value source - a
/// `WeakRef<W>` for the GObject path or a backend's weak handle.
#[derive(Debug)]
pub struct ForwardState<S, P>
where
    S: ContractSource<P> + Clone + 'static,
    P: Contract,
{
    /// Connection to emit the contract's signals on.
    connection: DBusConnection,
    /// The object path signals are emitted from - `P::OBJECT_PATH`
    /// for the canonical object, `<path>/<instance>` for instance
    /// endpoints.
    object_path: String,
    /// The value source - `variant_of` yields `None` once it is gone.
    source: S,
    /// Pending debounced emission.
    pending: Rc<RefCell<Option<SourceId>>>,
    /// Accumulated changes of the current settle window.
    changed: Rc<RefCell<ChangedProperties>>,
    /// `P` appears only in method signatures.
    contract: PhantomData<P>,
}

impl<S, P> Clone for ForwardState<S, P>
where
    S: ContractSource<P> + Clone + 'static,
    P: Contract,
{
    fn clone(&self) -> Self {
        Self {
            connection: self.connection.clone(),
            object_path: self.object_path.clone(),
            source: self.source.clone(),
            pending: self.pending.clone(),
            changed: self.changed.clone(),
            contract: PhantomData,
        }
    }
}

impl<S, P> ForwardState<S, P>
where
    S: ContractSource<P> + Clone + 'static,
    P: Contract,
{
    /// A fresh state reading values from `source` and emitting on
    /// `P::OBJECT_PATH`/`P::INTERFACE_NAME`.
    pub fn new(connection: &DBusConnection, source: S) -> Self {
        Self::new_at(connection, source, P::OBJECT_PATH)
    }

    /// Like [`Self::new`], but signals are emitted from `object_path`
    /// instead of `P::OBJECT_PATH` - the instance-endpoint variant.
    /// Watchers listening on `/io/smearor/<Contract>/<instance>` only
    /// see emissions coming from exactly that path.
    pub fn new_at(connection: &DBusConnection, source: S, object_path: &str) -> Self {
        Self {
            connection: connection.clone(),
            object_path: object_path.to_string(),
            source,
            pending: Rc::new(RefCell::new(None)),
            changed: Rc::new(RefCell::new(ChangedProperties::default())),
            contract: PhantomData,
        }
    }

    /// Records `property`'s current value and (re)arms the settle
    /// timer. A no-op once the source is gone.
    pub fn mark_changed(&self, property: P) {
        let Some(value) = self.source.variant_of(&property) else { return };
        self.changed.borrow_mut().insert(property.dbus_name(), value);
        if let Some(source_id) = self.pending.borrow_mut().take() {
            // Not `SourceId::remove` - that panics on a dead id
            // (context teardown); g_source_remove just returns false.
            unsafe { glib::ffi::g_source_remove(source_id.as_raw()) };
        }
        let forwarding = self.clone();
        *self.pending.borrow_mut() = Some(timeout_add_local(SIGNAL_SETTLE_DELAY, move || {
            // A `Break` source removes itself - drop the id so
            // `pending` never holds a dead one.
            *forwarding.pending.borrow_mut() = None;
            forwarding.emit_changed();
            ControlFlow::Break
        }));
    }

    /// The `PspecName`-reporting side of a change source: every name
    /// mapping to a contract property via [`Contract::from_pspec_name`]
    /// and passing `include` records a change. Feed the closure to a
    /// backend's `watch`; for GObject sources [`Self::watch`] arms
    /// `notify` directly.
    pub fn pspec_sink(&self, include: impl Fn(&P) -> bool + 'static) -> impl Fn(PspecName<'static>) + 'static {
        let forwarding = self.clone();
        move |name| forwarding.mark_pspec(&name, &include)
    }

    /// Arms `notify` on `object`: every pspec mapping to a contract
    /// property via [`Contract::from_pspec_name`] and passing `include`
    /// records a change. The returned guard detaches the handler on
    /// [`WatchGuard::disconnect`].
    pub fn watch<O: IsA<glib::Object>>(&self, object: &O, include: impl Fn(&P) -> bool + 'static) -> WatchGuard {
        let forwarding = self.clone();
        let handler = object.connect_notify_local(None, move |_object, pspec| {
            if let Ok(name) = PspecName::try_new(pspec.name()) {
                forwarding.mark_pspec(&name, &include);
            }
        });
        WatchGuard::notify(object.upcast_ref(), handler)
    }

    /// Records the change a pspec name stands for, when it maps to a
    /// contract property and `include` accepts it.
    fn mark_pspec(&self, name: &PspecName, include: &dyn Fn(&P) -> bool) {
        if let Some(property) = P::from_pspec_name(name)
            && include(&property)
        {
            self.mark_changed(property);
        }
    }

    /// Cancels a pending emission; called when the forwarding wiring
    /// disconnects so no signal fires after the service is gone.
    pub fn cancel_pending(&self) {
        if let Some(source_id) = self.pending.borrow_mut().take() {
            // Not `SourceId::remove` - that panics on a dead id
            // (context teardown); g_source_remove just returns false.
            unsafe { glib::ffi::g_source_remove(source_id.as_raw()) };
        }
    }

    /// Emits the accumulated changes: every [`Contract::extra_signals`]
    /// entry first, then a single `PropertiesChanged` carrying all of
    /// them.
    fn emit_changed(&self) {
        let changed = std::mem::take(&mut *self.changed.borrow_mut());
        if changed.is_empty() {
            return;
        }
        for (signal_name, payload) in P::extra_signals(&changed) {
            if let Err(error) = self
                .connection
                .emit_signal(None, &self.object_path, P::INTERFACE_NAME, signal_name.as_str(), Some(&payload))
            {
                warn!(%error, "service: failed to emit {}", signal_name);
            }
        }
        let properties_changed = (P::INTERFACE_NAME, changed.into_map(), Vec::<String>::new()).to_variant();
        if let Err(error) = self
            .connection
            .emit_signal(None, &self.object_path, PROPERTIES_INTERFACE, SIGNAL_PROPERTIES_CHANGED, Some(&properties_changed))
        {
            warn!(%error, "service: failed to emit PropertiesChanged");
        }
    }
}

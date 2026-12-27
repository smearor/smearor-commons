use std::cell::RefCell;
use std::marker::PhantomData;
use std::rc::Rc;
use std::time::Duration;

use gio::DBusConnection;
use glib::ControlFlow;
use glib::SourceId;
use glib::WeakRef;
use glib::prelude::*;
use glib::timeout_add_local;
use smearor_commons_contract::PspecName;
use smearor_commons_contract::well_known::PROPERTIES_INTERFACE;
use smearor_commons_contract::well_known::SIGNAL_PROPERTIES_CHANGED;
use tracing::warn;

use crate::glib_forward::ChangedProperties;
use crate::glib_forward::GlibContract;
use crate::glib_forward::NotifyConnection;

/// How long a property has to stay unchanged before `PropertiesChanged`
/// (and any contract-specific extra signals) are emitted. Per-frame
/// notifications - gesture drags, animations, map-building bursts -
/// collapse into a single settled emission.
pub const SIGNAL_SETTLE_DELAY: Duration = Duration::from_millis(200);

/// Shared state carried into `notify` callbacks: records changed
/// contract properties and (re)arms the debounced emission.
///
/// Constructed empty by the daemon's signal-forwarding wiring; every
/// `notify` calls [`ForwardState::mark_changed`], and once the settle
/// window elapses [`ForwardState::emit_changed`] fires each
/// [`GlibContract::extra_signals`] entry plus a single
/// `PropertiesChanged` carrying the accumulated map.
#[derive(Debug)]
pub struct ForwardState<W, P>
where
    W: IsA<glib::Object>,
    P: GlibContract<W> + 'static,
{
    /// Connection to emit the contract's signals on.
    connection: DBusConnection,
    /// Object the property values are read from; weak so dropping the
    /// source does not keep pending emissions alive.
    source: WeakRef<W>,
    /// Pending debounced emission.
    pending: Rc<RefCell<Option<SourceId>>>,
    /// Accumulated changes of the current settle window.
    changed: Rc<RefCell<ChangedProperties>>,
    /// `P` appears only in method signatures.
    contract: PhantomData<P>,
}

impl<W, P> Clone for ForwardState<W, P>
where
    W: IsA<glib::Object>,
    P: GlibContract<W> + 'static,
{
    fn clone(&self) -> Self {
        Self {
            connection: self.connection.clone(),
            source: self.source.clone(),
            pending: self.pending.clone(),
            changed: self.changed.clone(),
            contract: PhantomData,
        }
    }
}

impl<W, P> ForwardState<W, P>
where
    W: IsA<glib::Object>,
    P: GlibContract<W> + 'static,
{
    /// A fresh state emitting on `P::OBJECT_PATH`/`P::INTERFACE_NAME`.
    pub fn new(connection: &DBusConnection, source: &W) -> Self {
        Self {
            connection: connection.clone(),
            source: source.downgrade(),
            pending: Rc::new(RefCell::new(None)),
            changed: Rc::new(RefCell::new(ChangedProperties::default())),
            contract: PhantomData,
        }
    }

    /// Records `property`'s current value and (re)arms the settle
    /// timer. A no-op once the source object is gone.
    pub fn mark_changed(&self, property: P) {
        let Some(source) = self.source.upgrade() else { return };
        self.changed.borrow_mut().insert(property.dbus_name(), property.variant(&source));
        if let Some(source_id) = self.pending.borrow_mut().take() {
            source_id.remove();
        }
        let forwarding = self.clone();
        *self.pending.borrow_mut() = Some(timeout_add_local(SIGNAL_SETTLE_DELAY, move || {
            forwarding.emit_changed();
            ControlFlow::Break
        }));
    }

    /// Arms `notify` on `object`: every pspec mapping to a contract
    /// property via [`GlibContract::from_pspec_name`] and passing
    /// `include` records a change. The returned connection is detached
    /// by [`NotifyConnection::disconnect`].
    pub fn watch<O: IsA<glib::Object>>(&self, object: &O, include: impl Fn(&P) -> bool + 'static) -> NotifyConnection {
        let forwarding = self.clone();
        let handler = object.connect_notify_local(None, move |_, pspec| {
            if let Some(property) = PspecName::try_new(pspec.name()).ok().and_then(|name| P::from_pspec_name(&name))
                && include(&property)
            {
                forwarding.mark_changed(property);
            }
        });
        NotifyConnection::new(object.upcast_ref(), handler)
    }

    /// Cancels a pending emission; called when the forwarding wiring
    /// disconnects so no signal fires after the service is gone.
    pub fn cancel_pending(&self) {
        if let Some(source_id) = self.pending.borrow_mut().take() {
            source_id.remove();
        }
    }

    /// Emits the accumulated changes: every
    /// [`GlibContract::extra_signals`] entry first, then a single
    /// `PropertiesChanged` carrying all of them.
    fn emit_changed(&self) {
        let changed = std::mem::take(&mut *self.changed.borrow_mut());
        if changed.is_empty() {
            return;
        }
        for (signal_name, payload) in P::extra_signals(&changed) {
            if let Err(error) = self
                .connection
                .emit_signal(None, P::OBJECT_PATH, P::INTERFACE_NAME, signal_name.as_str(), Some(&payload))
            {
                warn!(%error, "service: failed to emit {}", signal_name);
            }
        }
        let properties_changed = (P::INTERFACE_NAME, changed.into_map(), Vec::<String>::new()).to_variant();
        if let Err(error) = self
            .connection
            .emit_signal(None, P::OBJECT_PATH, PROPERTIES_INTERFACE, SIGNAL_PROPERTIES_CHANGED, Some(&properties_changed))
        {
            warn!(%error, "service: failed to emit PropertiesChanged");
        }
    }
}

use crate::glib_forward::ChangedProperties;
use glib::Variant;
use glib::prelude::*;
use smearor_commons_contract::DBusPropertyName;
use smearor_commons_contract::PspecName;

/// The server-side projection of an `io.smearor.*` contract: the
/// name-only property vocabulary a GIO daemon declares for its
/// interface, independent of where the live values come from.
///
/// [`ContractSource`](crate::glib_forward::ContractSource) supplies the
/// value half: a GObject via [`GlibContract::variant`], or any other
/// stateful backend through its own dispatch.
pub trait Contract: Copy + 'static {
    /// The contract's D-Bus interface name (e.g. `io.smearor.Style1`).
    const INTERFACE_NAME: &'static str;

    /// The object path the interface is served at.
    const OBJECT_PATH: &'static str;

    /// Every property the interface covers - `from_pspec_name` and the
    /// daemons' XML-parity tests iterate it.
    const ALL: &'static [Self];

    /// The property's D-Bus name on the interface.
    fn dbus_name(&self) -> DBusPropertyName<'static>;

    /// The property's GObject name as `notify` emits it.
    fn pspec_name(&self) -> PspecName<'static>;

    /// The contract property a `notify` pspec maps to, if any -
    /// [`SignalForwarding::watch`](crate::glib_forward::SignalForwarding::watch)
    /// dispatches through it.
    fn from_pspec_name(name: &PspecName) -> Option<Self> {
        Self::ALL.iter().copied().find(|property| property.pspec_name() == *name)
    }

    /// Domain signals emitted alongside `PropertiesChanged` - the
    /// default is none. A contract returning `(signal_name, payload)`
    /// pairs here gets them emitted on [`Self::INTERFACE_NAME`] at
    /// [`Self::OBJECT_PATH`], after inspecting the settled changes.
    fn extra_signals(changed: &ChangedProperties) -> Vec<(DBusPropertyName<'static>, Variant)> {
        let _ = changed;
        Vec::new()
    }
}

/// A [`Contract`] whose live values are read from a GObject's
/// registered pspecs - the widget/control path of a daemon.
pub trait GlibContract<W>: Contract
where
    W: IsA<glib::Object>,
{
    /// The property's current value read from `source`, encoded as the
    /// `Variant` `PropertiesChanged` carries.
    fn variant(&self, source: &W) -> Variant;
}

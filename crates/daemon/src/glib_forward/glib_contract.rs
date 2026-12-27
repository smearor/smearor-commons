use crate::glib_forward::ChangedProperties;
use glib::Variant;
use smearor_commons_contract::DBusPropertyName;
use smearor_commons_contract::PspecName;

/// The server-side projection of an `io.smearor.*` contract: the
/// name-only property enum a GIO daemon declares for its interface.
///
/// Every contract's `dbus::property::*Property` implements this —
/// `dbus_name()`/`variant()` map the property set onto the interface
/// vocabulary and the live state of the object carrying the contract's
/// GObject properties, while the associated constants bind the
/// interface's identity so [`ForwardState`](crate::ForwardState) needs
/// no per-call-site configuration.
pub trait GlibContract<W>: Copy
where
    Self: 'static,
{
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

    /// The property's current value read from `source`, encoded as the
    /// `Variant` `PropertiesChanged` carries.
    fn variant(&self, source: &W) -> Variant;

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

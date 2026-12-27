use glib::ParamSpec;
use glib::SignalHandlerId;
use glib::Value;
use glib::prelude::*;

use crate::PspecName;

/// [`PspecName`]-typed variants of the `&str`-keyed `glib::Object`
/// property APIs: `set_property`, `notify` and `connect_notify_local`
/// take the GObject name as `&str` - passing a declared
/// `property_name::*` constant through the typed variants keeps the
/// call site free of `.as_str()` noise and guarantees a valid name.
pub trait PspecExt: IsA<glib::Object> {
    /// `connect_notify_local` restricted to a declared property name.
    fn connect_notify_pspec(&self, name: PspecName<'_>, f: impl Fn(&Self, &ParamSpec) + 'static) -> SignalHandlerId {
        self.connect_notify_local(Some(name.as_str()), f)
    }

    /// `notify` for a declared property name.
    fn notify_pspec(&self, name: PspecName<'_>) {
        self.notify(name.as_str());
    }

    /// `set_property` for a declared property name.
    fn set_property_pspec(&self, name: PspecName<'_>, value: impl Into<Value>) {
        self.set_property(name.as_str(), value);
    }
}

impl<T: IsA<glib::Object>> PspecExt for T {}

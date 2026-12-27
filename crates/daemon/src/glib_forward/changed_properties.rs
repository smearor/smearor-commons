use std::collections::BTreeMap;

use glib::Variant;
use smearor_commons_contract::DBusPropertyName;

/// The properties changed inside the current settle window: the
/// `a{sv}`-shaped set `PropertiesChanged` will carry, keyed by each
/// property's name on the contract's interface.
///
/// [`GlibContract::extra_signals`](crate::glib_forward::GlibContract::extra_signals)
/// implementations inspect it to decide which domain signals to emit
/// alongside `PropertiesChanged`. Iteration order is alphabetical by
/// property name, so equal change sets emit byte-identical payloads.
#[derive(Debug, Default)]
pub struct ChangedProperties(BTreeMap<DBusPropertyName<'static>, Variant>);

impl ChangedProperties {
    /// The settled value of `name`, if the property changed inside the
    /// window.
    pub fn get(&self, name: DBusPropertyName<'static>) -> Option<&Variant> {
        self.0.get(&name)
    }

    /// No property changed since the last emission.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Records `name`'s settled `value`, overwriting a pending change.
    pub(crate) fn insert(&mut self, name: DBusPropertyName<'static>, value: Variant) {
        self.0.insert(name, value);
    }

    /// The accumulated `a{sv}` map for serialization.
    pub(crate) fn into_map(self) -> BTreeMap<DBusPropertyName<'static>, Variant> {
        self.0
    }
}

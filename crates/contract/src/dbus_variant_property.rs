use zbus::OwnedVariant;

use crate::DBusProperty;
use crate::DBusPropertyName;

/// The `a{sv}` decode side of a [`DBusProperty`]: every property of a
/// `Properties.GetAll` reply or a `PropertiesChanged` argument resolves
/// through this.
pub trait DBusVariantProperty: DBusProperty {
    /// Decodes one `a{sv}` entry; unknown names and signature
    /// mismatches yield `None`.
    fn from_variant(name: &DBusPropertyName<'_>, value: &OwnedVariant) -> Option<Self>;
}

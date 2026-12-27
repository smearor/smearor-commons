use std::borrow::Borrow;
use std::fmt::Display;
use std::fmt::Formatter;
use std::ops::Deref;

use crate::InvalidDBusName;

/// A valid D-Bus member name (property, method or signal): ASCII
/// letters, digits and underscores, no leading digit, 1-255 bytes.
///
/// The `property::*` constants of the `io.smearor.*` model crates are
/// [`DBusPropertyName<'static>`], so a D-Bus member name can never be
/// confused with a GObject property name or an environment variable at
/// compile time. [`DBusPropertyName::new`] validates in `const`
/// contexts - an invalid constant is a compile error; wire-provided
/// names go through [`DBusPropertyName::try_new`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DBusPropertyName<'a>(&'a str);

/// Whether `bytes` satisfies the D-Bus member-name rules.
const fn is_member_name(bytes: &[u8]) -> bool {
    if bytes.is_empty() || bytes.len() > 255 {
        return false;
    }
    if bytes[0].is_ascii_digit() {
        return false;
    }
    let mut i = 0;
    while i < bytes.len() {
        let byte = bytes[i];
        if !(byte.is_ascii_alphanumeric() || byte == b'_') {
            return false;
        }
        i += 1;
    }
    true
}

impl<'a> DBusPropertyName<'a> {
    /// A `const`-callable constructor for declared contract names.
    ///
    /// # Panics
    ///
    /// Panics when `name` violates the member-name rules - in a `const`
    /// item this surfaces as a compile error.
    pub const fn new(name: &'a str) -> Self {
        assert!(is_member_name(name.as_bytes()), "invalid D-Bus member name");
        Self(name)
    }

    /// Validates a runtime-provided name (e.g. a wire `a{sv}` key).
    pub fn try_new(name: &'a str) -> Result<Self, InvalidDBusName> {
        if is_member_name(name.as_bytes()) {
            Ok(Self(name))
        } else {
            Err(InvalidDBusName(name.to_string()))
        }
    }

    /// The name as a plain string slice.
    pub const fn as_str(&self) -> &'a str {
        self.0
    }
}

impl Deref for DBusPropertyName<'_> {
    type Target = str;

    fn deref(&self) -> &str {
        self.0
    }
}

impl AsRef<str> for DBusPropertyName<'_> {
    fn as_ref(&self) -> &str {
        self.0
    }
}

impl Borrow<str> for DBusPropertyName<'_> {
    fn borrow(&self) -> &str {
        self.0
    }
}

impl Display for DBusPropertyName<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

impl PartialEq<str> for DBusPropertyName<'_> {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for DBusPropertyName<'_> {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl From<DBusPropertyName<'_>> for String {
    fn from(name: DBusPropertyName<'_>) -> Self {
        name.0.to_string()
    }
}

/// `s` on the wire - lets a `DBusPropertyName` key encode
/// `HashMap<DBusPropertyName, V>` as `a{sv}` directly, and lets a
/// property name ride as a `v` payload.
#[cfg(feature = "glib")]
impl glib::variant::StaticVariantType for DBusPropertyName<'_> {
    fn static_variant_type() -> std::borrow::Cow<'static, glib::VariantTy> {
        <str as glib::variant::StaticVariantType>::static_variant_type()
    }
}

/// `s` on the wire.
#[cfg(feature = "glib")]
impl glib::variant::ToVariant for DBusPropertyName<'_> {
    fn to_variant(&self) -> glib::Variant {
        self.0.to_variant()
    }
}

#[cfg(test)]
mod tests {
    use super::DBusPropertyName;

    #[test]
    fn member_names_validate() {
        assert!(DBusPropertyName::try_new("Rotation").is_ok());
        assert!(DBusPropertyName::try_new("_private").is_ok());
        assert!(DBusPropertyName::try_new("Property2").is_ok());
        assert!(DBusPropertyName::try_new("").is_err());
        assert!(DBusPropertyName::try_new("9lives").is_err());
        assert!(DBusPropertyName::try_new("io.smearor.Rotation1").is_err());
        assert!(DBusPropertyName::try_new("has space").is_err());
        assert!(DBusPropertyName::try_new("hyphen-ated").is_err());
        assert!(DBusPropertyName::try_new(&"x".repeat(256)).is_err());
    }

    #[test]
    fn name_compares_against_str() {
        const NAME: DBusPropertyName = DBusPropertyName::new("Rotation");
        assert_eq!(NAME, "Rotation");
        assert_ne!(NAME, "rotation");
        assert_eq!(NAME.as_str(), "Rotation");
        assert_eq!(NAME.to_string(), "Rotation");
    }

    #[test]
    fn name_borrows_as_str() {
        use std::collections::HashMap;
        let mut map: HashMap<DBusPropertyName, u8> = HashMap::new();
        map.insert(DBusPropertyName::new("Rotation"), 1);
        assert_eq!(map.get("Rotation"), Some(&1));
    }
}

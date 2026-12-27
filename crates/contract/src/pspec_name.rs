use std::borrow::Borrow;
use std::fmt::Display;
use std::fmt::Formatter;
use std::ops::Deref;

use crate::InvalidPspecName;

/// A valid GObject property name as `ParamSpec` registration and
/// `notify` emission use it: ASCII letters, digits, `-` and `_`,
/// starting with a letter or `_` (canonical form is kebab-case).
///
/// The `property_name::*` constants of the smearor widget crates are
/// [`PspecName<'static>`], so a GObject property name can never be
/// confused with a [`DBusPropertyName`](crate::DBusPropertyName) or an
/// environment variable at compile time. [`PspecName::new`] validates
/// in `const` contexts - an invalid constant is a compile error;
/// pspec names handed over by glib go through [`PspecName::try_new`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PspecName<'a>(&'a str);

/// Whether `bytes` satisfies the GObject property-name rules.
const fn is_pspec_name(bytes: &[u8]) -> bool {
    if bytes.is_empty() {
        return false;
    }
    if !(bytes[0].is_ascii_alphabetic() || bytes[0] == b'_') {
        return false;
    }
    let mut i = 1;
    while i < bytes.len() {
        let byte = bytes[i];
        if !(byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-') {
            return false;
        }
        i += 1;
    }
    true
}

impl<'a> PspecName<'a> {
    /// A `const`-callable constructor for declared property names.
    ///
    /// # Panics
    ///
    /// Panics when `name` violates the GObject property-name rules - in
    /// a `const` item this surfaces as a compile error.
    pub const fn new(name: &'a str) -> Self {
        assert!(is_pspec_name(name.as_bytes()), "invalid GObject property name");
        Self(name)
    }

    /// Validates a runtime-provided name (e.g. a `notify` pspec name).
    pub fn try_new(name: &'a str) -> Result<Self, InvalidPspecName> {
        if is_pspec_name(name.as_bytes()) {
            Ok(Self(name))
        } else {
            Err(InvalidPspecName(name.to_string()))
        }
    }

    /// The name as a plain string slice.
    pub const fn as_str(&self) -> &'a str {
        self.0
    }
}

impl Deref for PspecName<'_> {
    type Target = str;

    fn deref(&self) -> &str {
        self.0
    }
}

impl AsRef<str> for PspecName<'_> {
    fn as_ref(&self) -> &str {
        self.0
    }
}

impl Borrow<str> for PspecName<'_> {
    fn borrow(&self) -> &str {
        self.0
    }
}

impl Display for PspecName<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

impl PartialEq<str> for PspecName<'_> {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for PspecName<'_> {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl From<PspecName<'_>> for String {
    fn from(name: PspecName<'_>) -> Self {
        name.0.to_string()
    }
}

/// `s` on the wire.
#[cfg(feature = "glib")]
impl glib::variant::StaticVariantType for PspecName<'_> {
    fn static_variant_type() -> std::borrow::Cow<'static, glib::VariantTy> {
        <str as glib::variant::StaticVariantType>::static_variant_type()
    }
}

/// `s` on the wire.
#[cfg(feature = "glib")]
impl glib::variant::ToVariant for PspecName<'_> {
    fn to_variant(&self) -> glib::Variant {
        self.0.to_variant()
    }
}

#[cfg(test)]
mod tests {
    use super::PspecName;

    #[test]
    fn pspec_names_validate() {
        assert!(PspecName::try_new("background-opacity").is_ok());
        assert!(PspecName::try_new("_private").is_ok());
        assert!(PspecName::try_new("click_through").is_ok());
        assert!(PspecName::try_new("AnimationSpeed2").is_ok());
        assert!(PspecName::try_new("").is_err());
        assert!(PspecName::try_new("9lives").is_err());
        assert!(PspecName::try_new("-leading-dash").is_err());
        assert!(PspecName::try_new("has space").is_err());
        assert!(PspecName::try_new("BackgroundOpacity").is_ok());
    }

    #[test]
    fn invalid_pspec_name_panics_in_const_new() {
        let result = std::panic::catch_unwind(|| PspecName::new("9lives"));
        assert!(result.is_err());
    }
}

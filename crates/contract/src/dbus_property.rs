use std::fmt::Display;

use crate::DBusPropertyName;

/// The contract every `io.smearor.*` `*Property` enum implements.
///
/// `dbus_name()` exposes the declared D-Bus member name for encoding
/// and interface registration; `from_wire()` is the fallible inverse of
/// `dbus_name()` + [`Display`] for the `name=value` env/config
/// spelling. Per-enum error types stay associated
/// (`InvalidRotationProperty`, `InvalidSurfaceProperty`, ...).
pub trait DBusProperty: Sized + Display {
    /// The `name`/`value` parse-failure type.
    type Error;

    /// The property's declared D-Bus member name.
    fn dbus_name(&self) -> DBusPropertyName<'static>;

    /// Parses one `name=value` pair; `name` must already be a valid
    /// member name ([`DBusPropertyName::try_new`]).
    fn from_wire(name: &DBusPropertyName<'_>, value: &str) -> Result<Self, Self::Error>;
}

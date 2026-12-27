//! Well-known `org.freedesktop.DBus.*` names shared by every contract
//! implementation - identical on both the server (GIO) and client side.

/// The standard `org.freedesktop.DBus.Properties` interface - source of
/// the `PropertiesChanged` signal and target of `GetAll`/`Set`.
pub const PROPERTIES_INTERFACE: &str = "org.freedesktop.DBus.Properties";

/// `org.freedesktop.DBus.Properties.PropertiesChanged` - emitted on
/// [`PROPERTIES_INTERFACE`] carrying every property changed inside a
/// settle window.
pub const SIGNAL_PROPERTIES_CHANGED: &str = "PropertiesChanged";

/// `org.freedesktop.DBus.Error.InvalidArgs` - returned when a method
/// call's parameters don't match the interface signature.
pub const ERROR_INVALID_ARGS: &str = "org.freedesktop.DBus.Error.InvalidArgs";

/// `org.freedesktop.DBus.Error.UnknownMethod` - returned for method
/// names the interface does not declare.
pub const ERROR_UNKNOWN_METHOD: &str = "org.freedesktop.DBus.Error.UnknownMethod";

//! D-Bus contract vocabulary shared by the Smearor daemons and their
//! clients.
//!
//! - [`DBusPropertyName`]: a validated D-Bus member name - the type of
//!   the `property::*` constants in every `io.smearor.*` model crate,
//!   distinct from GObject property names and environment variables at
//!   compile time.
//! - [`DBusProperty`]: the uniform contract every `*Property` enum
//!   implements - `dbus_name()` for encoding, `from_wire()` for the
//!   `name=value` env/config spelling.
//! - [`DBusVariantProperty`] (`zbus` feature): the `a{sv}`-level decode
//!   - `from_variant()` over [`zbus::OwnedVariant`].
//! - [`PspecName`]: a validated GObject property name - the type of the
//!   `property_name::*` constants in the smearor widget crates, the
//!   GObject-side sibling of [`DBusPropertyName`].
//! - [`InterfaceXml`]: the member-filter machinery behind
//!   `*Capabilities::interface_xml` - cuts `<method>`/`<property>`
//!   nodes out of a canonical introspection document.
//! - [`ContractCapabilities`]: the bitflag contract behind every
//!   `*Capabilities` type - flag algebra, `supported_properties`/
//!   `supported_method`/`supports_property` and `interface_xml` ride on
//!   the member tables; `impl_contract_capability_ops!` emits the
//!   `BitOr`/`BitAnd` impls.

mod contract_capabilities;
mod dbus_property;
mod dbus_property_name;
#[cfg(feature = "zbus")]
mod dbus_variant_property;
mod instance_segment;
mod interface_xml;
mod invalid_dbus_name;
mod invalid_instance_segment;
mod invalid_pspec_name;
#[cfg(feature = "glib")]
mod pspec_ext;
mod pspec_name;
pub mod well_known;

pub use contract_capabilities::ContractCapabilities;
pub use dbus_property::DBusProperty;
pub use dbus_property_name::DBusPropertyName;
#[cfg(feature = "zbus")]
pub use dbus_variant_property::DBusVariantProperty;
pub use instance_segment::InstanceSegment;
pub use interface_xml::InterfaceMember;
pub use interface_xml::InterfaceXml;
pub use invalid_dbus_name::InvalidDBusName;
pub use invalid_instance_segment::InvalidInstanceSegment;
pub use invalid_pspec_name::InvalidPspecName;
#[cfg(feature = "glib")]
pub use pspec_ext::PspecExt;
pub use pspec_name::PspecName;

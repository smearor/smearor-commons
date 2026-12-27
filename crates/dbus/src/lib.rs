//! Generic D-Bus client for the Smearor ecosystem.
//!
//! [`DbusCall`] describes a fully resolved method call — destination, object path,
//! interface, method and ordered arguments — and deserializes straight from
//! configuration files, so applications can call *any* service on the session or
//! system bus without a generated proxy:
//!
//! ```toml
//! [toggle_floating.click_dbus]
//! destination = "io.smearor.HyprlandCtl"
//! path        = "/io/smearor/HyprlandCtl"
//! interface   = "io.smearor.HyprlandCtl1"
//! method      = "Dispatch"
//! args        = ["togglefloating"]
//! ```
//!
//! [`Bus`] hands out lazily established shared connections, [`DbusCall::invoke`]
//! returns the reply as generic [`zbus::Variant`]s and [`DbusCall::invoke_json`]
//! maps them to JSON. [`subscribe_signals`] yields raw messages which convert to
//! [`SignalEvent`]s; [`variant_to_json`] converts any D-Bus value to JSON.

mod bus;
mod dbus_arg;
mod dbus_call;
mod dbus_type;
mod error;
mod reply;
mod signal_event;
mod subscribe;
mod variant_ext;
mod variant_json;

pub use bus::Bus;
pub use dbus_arg::DbusArg;
pub use dbus_call::DbusCall;
pub use dbus_type::DbusType;
pub use error::DbusError;
pub use signal_event::SignalEvent;
pub use subscribe::subscribe_signals;
pub use variant_ext::VariantExt;
pub use variant_json::variant_to_json;

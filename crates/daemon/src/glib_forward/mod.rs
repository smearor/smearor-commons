//! Debounced `notify`-to-D-Bus forwarding for GIO contract servers.
//!
//! A daemon serving an `io.smearor.*` interface via
//! `gio::DBusConnection::register_object` mirrors GObject property
//! changes onto the bus: every `notify` records the property, a settle
//! window collapses bursts into one `PropertiesChanged`, plus any
//! contract-specific signals [`GlibContract::extra_signals`] declares.

mod changed_properties;
mod forward_state;
mod glib_contract;
mod notify_connection;
mod signal_forwarding;

pub use changed_properties::ChangedProperties;
pub use forward_state::ForwardState;
pub use forward_state::SIGNAL_SETTLE_DELAY;
pub use glib_contract::GlibContract;
pub use notify_connection::NotifyConnection;
pub use signal_forwarding::SignalForwarding;

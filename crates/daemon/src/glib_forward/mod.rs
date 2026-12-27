//! Debounced change-to-D-Bus forwarding for GIO contract servers.
//!
//! A daemon serving an `io.smearor.*` interface via
//! `gio::DBusConnection::register_object` mirrors property changes onto
//! the bus: every reported change records the property, a settle window
//! collapses bursts into one `PropertiesChanged`, plus any
//! contract-specific signals [`Contract::extra_signals`] declares.
//!
//! Two source shapes plug into the same machinery: GObject properties
//! ([`SignalForwarding::watch`], values via [`GlibContract::variant`])
//! and GObject-free backends ([`SignalForwarding::watch_fn`], values via
//! their [`ContractSource`] impl) - in both cases `GetAll` and
//! `PropertiesChanged` read live state, never a cache.

mod changed_properties;
mod contract_source;
mod forward_state;
mod glib_contract;
mod signal_forwarding;
mod watch_guard;

pub use changed_properties::ChangedProperties;
pub use contract_source::ContractSource;
pub use forward_state::ForwardState;
pub use forward_state::SIGNAL_SETTLE_DELAY;
pub use glib_contract::Contract;
pub use glib_contract::GlibContract;
pub use signal_forwarding::SignalForwarding;
pub use watch_guard::WatchGuard;

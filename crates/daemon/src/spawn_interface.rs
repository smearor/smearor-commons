//! `spawn_interface` - the shared spawn-and-warn shell behind every
//! daemon's interface wiring: a failed serve is logged with the
//! interface's [`DaemonInterface::name`], never fatal.

use crate::DaemonInterface;
use tokio::task::JoinHandle;
use tracing::warn;

/// Spawns `interface.serve()` on the current tokio runtime. An error
/// is logged with the interface's name - session-bus absence, taken
/// names and address-in-use must not kill a daemon's engine.
pub fn spawn_interface(interface: impl DaemonInterface) -> JoinHandle<()> {
    let name = interface.name();
    tokio::spawn(async move {
        if let Err(error) = interface.serve().await {
            warn!(%error, "{name} interface failed");
        }
    })
}

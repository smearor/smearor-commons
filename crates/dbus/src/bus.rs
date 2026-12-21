use crate::error::DbusError;
use serde::Deserialize;
use serde::Serialize;
use std::future::Future;
use std::sync::OnceLock;
use zbus::Connection;

static SESSION_CONNECTION: OnceLock<Connection> = OnceLock::new();
static SYSTEM_CONNECTION: OnceLock<Connection> = OnceLock::new();

/// The bus a [`crate::DbusCall`] is invoked on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bus {
    /// The per-user session bus (the default).
    #[default]
    Session,
    /// The system-wide bus.
    System,
}

impl Bus {
    /// Returns the shared connection for this bus, establishing it on first use.
    ///
    /// Concurrent first calls may race to connect; the winning connection is kept
    /// and the redundant one dropped.
    pub async fn connection(self) -> Result<&'static Connection, DbusError> {
        match self {
            Bus::Session => shared_connection(&SESSION_CONNECTION, Connection::session()).await,
            Bus::System => shared_connection(&SYSTEM_CONNECTION, Connection::system()).await,
        }
    }
}

async fn shared_connection(
    cell: &'static OnceLock<Connection>,
    connect: impl Future<Output = zbus::Result<Connection>>,
) -> Result<&'static Connection, DbusError> {
    if let Some(connection) = cell.get() {
        return Ok(connection);
    }
    let connection = connect.await?;
    Ok(cell.get_or_init(|| connection))
}

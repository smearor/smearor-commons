use crate::bus::Bus;
use crate::dbus_arg::DbusArg;
use crate::error::DbusError;
use crate::reply::body_variants;
use crate::variant_json::variants_to_json;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value as JsonValue;
use tracing::debug;
use zbus::Connection;
use zbus::Structure;
use zbus::Variant;

/// A fully resolved D-Bus method call, deserializable from configuration.
///
/// ```toml
/// [toggle_floating.click_dbus]
/// destination = "io.smearor.HyprlandCtl"
/// path        = "/io/smearor/HyprlandCtl"
/// interface   = "io.smearor.HyprlandCtl1"
/// method      = "Dispatch"
/// args        = ["togglefloating"]
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DbusCall {
    /// The service name to call — a well-known or unique bus name.
    pub destination: String,
    /// The object path on the destination service.
    pub path: String,
    /// The interface exposing the method.
    pub interface: String,
    /// The method member name.
    pub method: String,
    /// The bus to invoke the call on — defaults to the session bus.
    #[serde(default)]
    pub bus: Bus,
    /// The method arguments, in call order.
    #[serde(default)]
    pub args: Vec<DbusArg>,
}

impl DbusCall {
    /// Invokes the call on its configured bus and returns the reply arguments.
    pub async fn invoke(&self) -> Result<Vec<Variant<'static>>, DbusError> {
        self.invoke_on(self.bus.connection().await?).await
    }

    /// Invokes the call on an explicit connection and returns the reply arguments.
    pub async fn invoke_on(&self, connection: &Connection) -> Result<Vec<Variant<'static>>, DbusError> {
        debug!("dbus call {} {} {}.{}", self.destination, self.path, self.interface, self.method);
        let message = if self.args.is_empty() {
            connection
                .call_method(Some(self.destination.as_str()), self.path.as_str(), Some(self.interface.as_str()), self.method.as_str(), &())
                .await?
        } else {
            let mut builder = Structure::builder();
            for (index, arg) in self.args.iter().enumerate() {
                builder.push_value(arg.to_variant(index)?);
            }
            connection
                .call_method(
                    Some(self.destination.as_str()),
                    self.path.as_str(),
                    Some(self.interface.as_str()),
                    self.method.as_str(),
                    &builder.build()?,
                )
                .await?
        };
        body_variants(&message.body())
    }

    /// Invokes the call and converts the reply body to a single JSON value:
    /// `null` for an empty reply, the bare value for one return value and an
    /// array for several.
    pub async fn invoke_json(&self) -> Result<JsonValue, DbusError> {
        let variants = self.invoke().await?;
        variants_to_json(&variants)
    }
}

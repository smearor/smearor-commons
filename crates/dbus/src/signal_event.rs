use crate::error::DbusError;
use crate::reply::body_variants;
use crate::variant_json::variants_to_json;
use serde_json::Value as JsonValue;
use zbus::Message;
use zbus::Variant;

/// A received D-Bus signal with its decoded body values.
#[derive(Debug)]
pub struct SignalEvent {
    /// The signal member name.
    pub member: String,
    /// The interface the signal belongs to, if present.
    pub interface: Option<String>,
    /// The object path the signal was emitted on, if present.
    pub path: Option<String>,
    /// The decoded body values.
    pub body: Vec<Variant<'static>>,
}

impl SignalEvent {
    /// The signal body converted to JSON: `null` for an empty body, the bare
    /// value for a single value and an array for several.
    pub fn body_json(&self) -> Result<JsonValue, DbusError> {
        variants_to_json(&self.body)
    }
}

impl TryFrom<Message> for SignalEvent {
    type Error = DbusError;

    fn try_from(message: Message) -> Result<Self, Self::Error> {
        let header = message.header();
        let body = body_variants(&message.body())?;
        Ok(SignalEvent {
            member: header.member().map(ToString::to_string).unwrap_or_default(),
            interface: header.interface().map(ToString::to_string),
            path: header.path().map(ToString::to_string),
            body,
        })
    }
}

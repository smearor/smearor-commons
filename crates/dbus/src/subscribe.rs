use crate::error::DbusError;
use zbus::Connection;
use zbus::MatchRule;
use zbus::MessageStream;

/// Subscribes to D-Bus signals matching `match_rule` on `connection`.
///
/// The returned stream yields raw [`zbus::Message`]s; convert each to a
/// [`crate::SignalEvent`] with `SignalEvent::try_from` for decoded bodies.
pub async fn subscribe_signals(connection: &Connection, match_rule: MatchRule<'_>) -> Result<MessageStream, DbusError> {
    Ok(MessageStream::for_match_rule(match_rule, connection, None).await?)
}

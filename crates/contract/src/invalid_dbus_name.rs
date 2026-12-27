/// Rejection of a string that is not a valid D-Bus member name: names
/// consist of ASCII letters, digits and underscores, must not begin
/// with a digit, must be non-empty and at most 255 bytes long.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("'{0}' is not a valid D-Bus member name")]
pub struct InvalidDBusName(pub String);

#[cfg(test)]
mod tests {
    use super::InvalidDBusName;

    #[test]
    fn invalid_dbus_name_displays_the_offending_input() {
        assert_eq!(InvalidDBusName("9lives".to_string()).to_string(), "'9lives' is not a valid D-Bus member name");
    }
}

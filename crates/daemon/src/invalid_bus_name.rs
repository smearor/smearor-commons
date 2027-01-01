/// Rejection of a string that is not a valid D-Bus well-known name:
/// names consist of `.`-separated elements of ASCII letters, digits
/// and underscores, need at least one dot, no element may start with
/// a digit and the whole name is at most 255 bytes long.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("'{0}' is not a valid D-Bus well-known name")]
pub struct InvalidBusName(pub String);

#[cfg(test)]
mod tests {
    use super::InvalidBusName;

    #[test]
    fn invalid_bus_name_displays_the_offending_input() {
        assert_eq!(InvalidBusName("9.invalid".to_string()).to_string(), "'9.invalid' is not a valid D-Bus well-known name");
    }
}

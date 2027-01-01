/// Rejection of a string that sanitizes to an empty instance
/// segment: every character outside `[A-Za-z0-9_]` maps to `_`, so
/// only an empty input can fail.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("'{0}' does not yield an instance segment")]
pub struct InvalidInstanceSegment(pub String);

#[cfg(test)]
mod tests {
    use super::InvalidInstanceSegment;

    #[test]
    fn invalid_instance_segment_displays_the_offending_input() {
        assert_eq!(InvalidInstanceSegment("".to_string()).to_string(), "'' does not yield an instance segment");
    }
}

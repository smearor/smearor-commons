/// Error returned when parsing an invalid `ExclusiveZone` wire value.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid exclusive zone '{input}': expected `0`, `-1`, `-2` or a positive pixel count")]
pub struct ParseExclusiveZoneError {
    /// The invalid input string.
    pub input: String,
}

impl ParseExclusiveZoneError {
    /// Creates a parse error for the given input.
    pub(crate) fn new(input: &str) -> Self {
        Self { input: input.to_string() }
    }
}

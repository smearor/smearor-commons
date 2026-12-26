/// Error returned when parsing an invalid display mode name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid display mode '{input}': expected windowed, fullscreen or layer")]
pub struct ParseDisplayModeError {
    /// The invalid input string.
    pub input: String,
}

impl ParseDisplayModeError {
    /// Creates a parse error for the given input.
    pub(crate) fn new(input: &str) -> Self {
        Self { input: input.to_string() }
    }
}

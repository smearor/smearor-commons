/// Error returned when parsing an invalid keyboard interactivity mode.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid keyboard interactivity '{input}': expected none, exclusive or on-demand")]
pub struct ParseKeyboardInteractivityError {
    /// The invalid input string.
    pub input: String,
}

impl ParseKeyboardInteractivityError {
    /// Creates a parse error for the given input.
    pub(crate) fn new(input: &str) -> Self {
        Self { input: input.to_string() }
    }
}

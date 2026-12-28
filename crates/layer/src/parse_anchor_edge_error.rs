/// Error returned when parsing an invalid edge name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid edge '{input}': expected top, bottom, left or right")]
pub struct ParseAnchorEdgeError {
    /// The invalid input string.
    pub input: String,
}

impl ParseAnchorEdgeError {
    /// Creates a parse error for the given input.
    pub(crate) fn new(input: &str) -> Self {
        Self { input: input.to_string() }
    }
}

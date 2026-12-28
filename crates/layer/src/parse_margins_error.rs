/// Error returned when parsing an invalid `edge=pixels` margin pair.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid margin pair '{input}': expected edge=pixels, e.g. top=12")]
pub struct ParseMarginsError {
    /// The offending `edge=pixels` segment.
    pub input: String,
}

impl ParseMarginsError {
    /// Creates a parse error for the given input.
    pub(crate) fn new(input: &str) -> Self {
        Self { input: input.to_string() }
    }
}

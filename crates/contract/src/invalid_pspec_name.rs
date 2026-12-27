/// Rejection of a string that is not a valid GObject property name:
/// names consist of ASCII letters, digits, `-` and `_`, must begin
/// with a letter or `_`, and must be non-empty.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("'{0}' is not a valid GObject property name")]
pub struct InvalidPspecName(pub String);

#[cfg(test)]
mod tests {
    use super::InvalidPspecName;

    #[test]
    fn invalid_pspec_name_displays_the_offending_input() {
        assert_eq!(InvalidPspecName("9lives".to_string()).to_string(), "'9lives' is not a valid GObject property name");
    }
}

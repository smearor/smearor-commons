use thiserror::Error;

/// The error type of `smearor-commons-dbus`.
#[derive(Debug, Error)]
pub enum DbusError {
    /// A D-Bus connection, call, marshalling or deserialization failure.
    #[error("dbus: {0}")]
    Zbus(#[from] zbus::Error),
    /// A call argument could not be mapped to a D-Bus type.
    #[error("argument {index}: {reason}")]
    InvalidArgument {
        /// The position of the offending argument in the call.
        index: usize,
        /// Why the argument could not be converted.
        reason: String,
    },
    /// A reply or signal body signature is not supported.
    #[error("unsupported body signature `{0}`")]
    UnsupportedSignature(String),
    /// A reply or signal value cannot be represented as JSON.
    #[error("cannot convert `{0}` to JSON")]
    JsonConversion(&'static str),
}

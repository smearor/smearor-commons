//! `GlError` - the GL effect module's failure type.

use thiserror::Error;

/// Everything that can go wrong in GL effect land: parameter
/// validation, shader/FBO setup and registry lookups.
#[derive(Debug, Error)]
pub enum GlError {
    /// A parameter key is unknown or its value has the wrong shape.
    #[error("invalid effect parameter {field}: {reason}")]
    Param {
        /// The dotted field path that failed (`palette[2]`).
        field: String,
        /// Why it failed.
        reason: String,
    },
    /// Shader compile/link or GL object setup failed.
    #[error("GL setup failed: {0}")]
    Gl(String),
    /// The registry has no effect under this name.
    #[error("unknown effect: {0}")]
    UnknownEffect(String),
}

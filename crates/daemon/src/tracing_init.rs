use crate::DaemonError;

/// Initializes `tracing` logging with an env-filter directive chain:
/// the explicit `filter`, else `RUST_LOG`, else `info`.
///
/// Returns [`DaemonError::TracingInit`] if a global subscriber is
/// already set - callers that may share a process with other
/// initializers should treat that as non-fatal.
#[cfg(feature = "tracing-subscriber")]
pub fn init_tracing(filter: Option<&str>) -> Result<(), DaemonError> {
    use tracing_subscriber::EnvFilter;
    let env_filter = filter
        .map(str::to_owned)
        .or_else(|| std::env::var("RUST_LOG").ok())
        .map(EnvFilter::new)
        .unwrap_or_else(|| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .try_init()
        .map_err(DaemonError::TracingInit)
}

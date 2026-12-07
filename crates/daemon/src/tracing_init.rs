use crate::DaemonError;

/// Initializes `tracing` logging with an env-filter directive chain:
/// the explicit `filter`, else `RUST_LOG`, else `info`, writing to
/// stdout.
///
/// Returns [`DaemonError::TracingInit`] if a global subscriber is
/// already set - callers that may share a process with other
/// initializers should treat that as non-fatal.
#[cfg(feature = "tracing-subscriber")]
pub fn init_tracing(filter: Option<&str>) -> Result<(), DaemonError> {
    init_tracing_to(std::io::stdout, filter)
}

/// Initializes `tracing` logging like [`init_tracing`] but writes to
/// `writer` instead of stdout - daemons serving a protocol on stdout
/// (e.g. MCP stdio) pass `std::io::stderr` so log lines cannot corrupt
/// the wire.
///
/// Returns [`DaemonError::TracingInit`] if a global subscriber is
/// already set - callers that may share a process with other
/// initializers should treat that as non-fatal.
#[cfg(feature = "tracing-subscriber")]
pub fn init_tracing_to<W>(writer: W, filter: Option<&str>) -> Result<(), DaemonError>
where
    W: for<'writer> tracing_subscriber::fmt::writer::MakeWriter<'writer> + Send + Sync + 'static,
{
    use tracing_subscriber::EnvFilter;
    let env_filter = filter
        .map(str::to_owned)
        .or_else(|| std::env::var("RUST_LOG").ok())
        .map(EnvFilter::new)
        .unwrap_or_else(|| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_writer(writer)
        .try_init()
        .map_err(DaemonError::TracingInit)
}

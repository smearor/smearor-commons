/// Waits for the process's shutdown signal.
///
/// Unix: `SIGTERM` (systemd `systemctl stop`, service managers) or
/// `SIGINT` (Ctrl+C). Other platforms: Ctrl+C.
#[cfg(all(unix, feature = "tokio"))]
pub async fn wait_for_shutdown_signal() -> std::io::Result<()> {
    use tokio::signal::unix::SignalKind;
    use tokio::signal::unix::signal;
    let mut sigterm = signal(SignalKind::terminate())?;
    let mut sigint = signal(SignalKind::interrupt())?;
    tokio::select! {
        _ = sigterm.recv() => {}
        _ = sigint.recv() => {}
    }
    Ok(())
}

/// Waits for the process's shutdown signal (Ctrl+C).
#[cfg(all(not(unix), feature = "tokio"))]
pub async fn wait_for_shutdown_signal() -> std::io::Result<()> {
    tokio::signal::ctrl_c().await
}

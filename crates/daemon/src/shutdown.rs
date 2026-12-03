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

/// Waits for the shutdown signal, then reports `STOPPING=1` - the
/// ready-made graceful-stop future for an engine loop's `select!`
/// arm or a daemon's main.
///
/// `TimeoutStopSec` accounting starts when `STOPPING=1` lands, so
/// sending it right after the signal - before the engine's final
/// work (state flush, child stops) - gives systemd correct timing.
/// Outside `Type=notify` units the datagram is a no-op. The wait
/// error surfaces as `Err` - callers decide whether to keep running
/// (`std::future::pending`) or exit.
#[cfg(feature = "tokio")]
pub async fn wait_for_shutdown_and_stopping() -> std::io::Result<()> {
    wait_for_shutdown_signal().await?;
    crate::sd_notify::stopping()?;
    Ok(())
}

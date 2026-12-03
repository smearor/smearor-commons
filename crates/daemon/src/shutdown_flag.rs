//! The shutdown flag for synchronous engine loops that cannot await
//! [`wait_for_shutdown_and_stopping`](crate::wait_for_shutdown_and_stopping).

use crate::wait_for_shutdown_and_stopping;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use tracing::warn;

/// Shared flag flipped when the process receives `SIGTERM`/`SIGINT`.
///
/// Synchronous engine loops (a blocking `poll` on a device fd) cannot
/// `select!` on [`wait_for_shutdown_and_stopping`] - instead a small
/// background runtime awaits the signal and flips the flag, which the
/// loop polls once per iteration via [`Self::is_set`].
///
/// Without a spawned flag the default signal disposition applies.
pub struct ShutdownFlag {
    /// `true` once the waiter observed the shutdown signal.
    flag: Arc<AtomicBool>,
}

impl ShutdownFlag {
    /// Spawns the waiter thread: a small `current_thread` runtime
    /// awaits [`wait_for_shutdown_and_stopping`] - on the signal it
    /// sends `STOPPING=1` (starting `TimeoutStopSec` accounting - a
    /// no-op outside `Type=notify` units) and flips the flag.
    ///
    /// A runtime that cannot be built only loses the graceful path:
    /// the flag stays unset and the default disposition applies.
    pub fn spawn() -> Self {
        let flag = Arc::new(AtomicBool::new(false));
        let observed = flag.clone();
        std::thread::spawn(move || {
            let Ok(runtime) = tokio::runtime::Builder::new_current_thread().enable_all().build() else {
                warn!("shutdown waiter: tokio runtime unavailable - signals use default disposition");
                return;
            };
            runtime.block_on(async move {
                match wait_for_shutdown_and_stopping().await {
                    Ok(()) => observed.store(true, Ordering::SeqCst),
                    Err(error) => {
                        warn!(%error, "shutdown waiter failed - signals use default disposition")
                    }
                }
            });
        });
        Self { flag }
    }

    /// Whether the shutdown signal arrived - poll once per loop turn.
    pub fn is_set(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_starts_unset() {
        let flag = ShutdownFlag::spawn();
        assert!(!flag.is_set());
    }
}

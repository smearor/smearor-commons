//! `sd_notify` without `libsystemd` - the protocol is a single unix
//! datagram to the address in `$NOTIFY_SOCKET`, so `std` suffices.

mod poll_watchdog;
#[cfg(feature = "tokio")]
mod watchdog;

pub use poll_watchdog::PollWatchdog;
#[cfg(feature = "tokio")]
pub use watchdog::Watchdog;

use std::io;
#[cfg(unix)]
use std::os::unix::ffi::OsStringExt;
use std::path::Path;
use std::path::PathBuf;
use std::time::Duration;
use tracing::debug;

/// `NOTIFY_SOCKET` environment variable systemd sets for `Type=notify`
/// services.
const NOTIFY_SOCKET_ENV: &str = "NOTIFY_SOCKET";

/// `WATCHDOG_USEC` environment variable - the watchdog interval in
/// microseconds when `WatchdogSec=` is configured.
const WATCHDOG_USEC_ENV: &str = "WATCHDOG_USEC";

/// Tells systemd the service finished starting - interfaces bound and
/// serving. With `Type=notify`, `systemctl start` returns only after
/// this datagram.
///
/// No-op (`Ok(false)`) when not running under `Type=notify`.
pub fn ready() -> io::Result<bool> {
    notify("READY=1")
}

/// Tells systemd the service begins its shutdown - send early in the
/// SIGTERM handler so `TimeoutStopSec` accounting starts correctly.
pub fn stopping() -> io::Result<bool> {
    notify("STOPPING=1")
}

/// Watchdog keepalive for `WatchdogSec=` - feed at least once per
/// half of [`watchdog_interval`], or systemd kills the service as hung.
pub fn watchdog() -> io::Result<bool> {
    notify("WATCHDOG=1")
}

/// Free-form status text shown in `systemctl status`.
pub fn status(text: &str) -> io::Result<bool> {
    notify(&format!("STATUS={text}"))
}

/// Sends a raw `sd_notify` state string to `$NOTIFY_SOCKET`.
///
/// Returns `Ok(false)` when the variable is unset - the service is not
/// running under `Type=notify` and notifications are dropped by design.
/// Supports filesystem paths and Linux abstract sockets (`@name`).
pub fn notify(state: &str) -> io::Result<bool> {
    match std::env::var_os(NOTIFY_SOCKET_ENV) {
        Some(socket) => notify_to(PathBuf::from(socket).as_path(), state),
        None => Ok(false),
    }
}

/// The watchdog interval systemd configured (`WATCHDOG_USEC`), `None`
/// when `WatchdogSec=` is not set.
///
/// `RuntimeLoop::run` feeds [`watchdog`] at half this interval.
pub fn watchdog_interval() -> Option<Duration> {
    std::env::var(WATCHDOG_USEC_ENV).ok().and_then(|raw| parse_watchdog_usec(&raw))
}

/// Parses a `WATCHDOG_USEC` value (microseconds).
#[cfg(unix)]
fn parse_watchdog_usec(raw: &str) -> Option<Duration> {
    raw.trim().parse::<u64>().ok().filter(|usec| *usec > 0).map(Duration::from_micros)
}

/// Sends `state` to `socket` - extracted so tests can pass a real path
/// without touching the environment.
#[cfg(unix)]
fn notify_to(socket: &Path, state: &str) -> io::Result<bool> {
    use std::os::unix::net::UnixDatagram;
    // Linux abstract sockets arrive as `@name` - the kernel reads a
    // leading NUL as the abstract namespace marker.
    let socket = match socket.as_os_str().as_encoded_bytes().strip_prefix(b"@") {
        Some(name) => {
            let mut bytes = vec![0u8];
            bytes.extend_from_slice(name);
            PathBuf::from(std::ffi::OsString::from_vec(bytes))
        }
        None => socket.to_path_buf(),
    };
    let datagram = UnixDatagram::unbound()?;
    datagram.connect(socket)?;
    datagram.send(state.as_bytes())?;
    debug!(state, "sent sd_notify");
    Ok(true)
}

#[cfg(not(unix))]
fn notify_to(_socket: &Path, _state: &str) -> io::Result<bool> {
    Ok(false)
}

#[cfg(not(unix))]
fn parse_watchdog_usec(_raw: &str) -> Option<Duration> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_watchdog_usec() {
        assert_eq!(parse_watchdog_usec("5000000"), Some(Duration::from_secs(5)));
        assert_eq!(parse_watchdog_usec("0"), None);
        assert_eq!(parse_watchdog_usec("garbage"), None);
        assert_eq!(parse_watchdog_usec(""), None);
    }

    #[cfg(unix)]
    #[test]
    fn notify_to_delivers_datagram() {
        use std::os::unix::net::UnixDatagram;
        let dir = std::env::temp_dir().join(format!("sd-notify-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("create dir");
        let path = dir.join("notify.sock");
        let receiver = UnixDatagram::bind(&path).expect("bind");
        receiver.set_read_timeout(Some(Duration::from_secs(2))).expect("timeout");

        assert!(notify_to(&path, "READY=1").expect("notify"));
        let mut buf = [0u8; 64];
        let len = receiver.recv(&mut buf).expect("recv");
        assert_eq!(&buf[..len], b"READY=1");
        std::fs::remove_dir_all(&dir).ok();
    }
}

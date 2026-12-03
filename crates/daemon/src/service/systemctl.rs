//! The `systemctl --user` subprocess wrapper - the protocol surface for
//! unit lifecycle, no libsystemd needed.

use crate::DaemonError;
use std::process::Command;

/// Runs `systemctl --user <args>`; a non-zero exit carries stderr as
/// the error (e.g. "Failed to connect to bus" outside systemd
/// sessions).
pub(crate) fn systemctl(args: &[&str]) -> Result<(), DaemonError> {
    let output = Command::new("systemctl")
        .arg("--user")
        .args(args)
        .output()
        .map_err(|source| DaemonError::SystemctlSpawn { args: args.join(" "), source })?;
    if output.status.success() {
        return Ok(());
    }
    Err(DaemonError::Systemctl {
        args: args.join(" "),
        stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
    })
}

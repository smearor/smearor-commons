use crate::DaemonError;
use crate::RestartPolicy;
use crate::service::systemctl::systemctl;
use smearor_commons_xdg::AppDirs;
use smearor_commons_xdg::AppName;
use std::path::Path;
use std::path::PathBuf;
use std::time::Duration;

/// A systemd user service unit - rendered, written and driven through
/// `systemctl --user`.
///
/// `ServiceUnit::new` gives the ecosystem defaults (`Type=notify`,
/// watchdog and stop budgets, `graphical-session.target` lifecycle);
/// fields are public for per-daemon adjustments. `ExecStart` is not a
/// field - it is resolved from `std::env::current_exe()` at install
/// time so dev builds and `cargo install` binaries land correctly.
#[derive(Debug, Clone)]
pub struct ServiceUnit {
    /// The unit name - also the file stem of `<name>.service`.
    pub name: AppName,
    /// `Description=` in `[Unit]`.
    pub description: String,
    /// Extra arguments appended to `ExecStart` after the executable.
    pub exec_args: Vec<String>,
    /// `SupplementaryGroups=` - device-access groups (e.g. `input`,
    /// `uinput`) the unit relies on; empty for daemons without
    /// device-node access.
    pub supplementary_groups: Vec<String>,
    /// Whether to emit `Type=notify` + `NotifyAccess=main`.
    pub notify: bool,
    /// `WatchdogSec=` - pairs with `RuntimeLoop`'s or `Watchdog`'s
    /// automatic feeding.
    pub watchdog: Option<Duration>,
    /// `TimeoutStopSec=` - budget for the graceful SIGTERM path.
    pub timeout_stop: Option<Duration>,
    /// `Restart=` policy.
    pub restart: RestartPolicy,
    /// `RestartSec=`.
    pub restart_sec: Option<Duration>,
    /// `WantedBy=` in `[Install]` - the activation target.
    pub wanted_by: String,
    /// `PartOf=` in `[Unit]` - stops together with the target.
    pub part_of: Option<String>,
    /// `After=` in `[Unit]` - ordering dependency.
    pub after: Option<String>,
}

impl ServiceUnit {
    /// A unit with the ecosystem defaults: notify, 30 s watchdog,
    /// 15 s stop budget, `on-failure` restarts and a
    /// `graphical-session.target` lifecycle.
    pub fn new(name: impl Into<AppName>, description: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            exec_args: Vec::new(),
            supplementary_groups: Vec::new(),
            notify: true,
            watchdog: Some(Duration::from_secs(30)),
            timeout_stop: Some(Duration::from_secs(15)),
            restart: RestartPolicy::default(),
            restart_sec: Some(Duration::from_secs(1)),
            wanted_by: "graphical-session.target".to_string(),
            part_of: Some("graphical-session.target".to_string()),
            after: Some("graphical-session.target".to_string()),
        }
    }

    /// The unit file name (`<name>.service`).
    pub fn service_name(&self) -> String {
        format!("{}.service", self.name)
    }

    /// The target path under `$XDG_CONFIG_HOME/systemd/user/`.
    pub fn unit_path(&self) -> Result<PathBuf, DaemonError> {
        AppDirs::config_root()
            .map(|root| root.join("systemd").join("user").join(self.service_name()))
            .ok_or(DaemonError::NoConfigDir)
    }

    /// Renders the unit text - `ExecStart` leads with `executable`.
    /// Pure, so tests cover the file shape without I/O.
    pub fn render(&self, executable: &Path) -> String {
        let mut unit = format!("[Unit]\nDescription={description}\n", description = self.description,);
        if let Some(part_of) = &self.part_of {
            unit.push_str(&format!("PartOf={part_of}\n"));
        }
        if let Some(after) = &self.after {
            unit.push_str(&format!("After={after}\n"));
        }
        unit.push_str("\n[Service]\n");
        if self.notify {
            unit.push_str("Type=notify\nNotifyAccess=main\n");
        }
        if let Some(watchdog) = self.watchdog {
            unit.push_str(&format!("WatchdogSec={}\n", systemd_duration(watchdog)));
        }
        if let Some(timeout_stop) = self.timeout_stop {
            unit.push_str(&format!("TimeoutStopSec={}\n", systemd_duration(timeout_stop)));
        }
        if !self.supplementary_groups.is_empty() {
            unit.push_str(&format!("SupplementaryGroups={}\n", self.supplementary_groups.join(" ")));
        }
        let args = self
            .exec_args
            .iter()
            .map(|arg| systemd_escape(arg))
            .fold(String::new(), |line, arg| format!("{line} {arg}"));
        unit.push_str(&format!("ExecStart={}{args}\n", executable.display()));
        unit.push_str(&format!("Restart={}\n", self.restart));
        if let Some(restart_sec) = self.restart_sec {
            unit.push_str(&format!("RestartSec={}\n", systemd_duration(restart_sec)));
        }
        unit.push_str(&format!("\n[Install]\nWantedBy={}\n", self.wanted_by));
        unit
    }

    /// Writes the unit to `systemd/user/` (atomic: tempfile + rename),
    /// then runs `daemon-reload` and `enable` - `--now` when `now` is
    /// set. `ExecStart` resolves the running executable, so call this
    /// from the binary to install. Returns the written path.
    pub fn install(&self, now: bool) -> Result<PathBuf, DaemonError> {
        let path = self.unit_path()?;
        let executable = std::env::current_exe().map_err(|source| DaemonError::CurrentExe { source })?;
        write_atomic(&path, &self.render(&executable))?;
        systemctl(&["daemon-reload"])?;
        let service = self.service_name();
        let mut args = vec!["enable"];
        if now {
            args.push("--now");
        }
        args.push(&service);
        systemctl(&args)?;
        Ok(path)
    }

    /// Stops and disables the unit (best-effort - a missing or stopped
    /// service is fine), removes the unit file and reloads the manager.
    /// File-system errors surface; `systemctl` failures are tolerated
    /// since the unit may not exist on the manager side.
    pub fn uninstall(&self) -> Result<(), DaemonError> {
        let _ = systemctl(&["disable", "--now", &self.service_name()]);
        let path = self.unit_path()?;
        if path.exists() {
            std::fs::remove_file(&path).map_err(|source| DaemonError::UnitWrite { path: path.clone(), source })?;
        }
        let _ = systemctl(&["daemon-reload"]);
        Ok(())
    }
}

/// Formats a duration the systemd way (`30s`, `500ms`).
fn systemd_duration(duration: Duration) -> String {
    if duration.subsec_millis() == 0 {
        format!("{}s", duration.as_secs())
    } else {
        format!("{}ms", duration.as_millis())
    }
}

/// Quotes a word for `ExecStart`: `%` is systemd's specifier escape
/// (doubled), whitespace forces double quotes.
fn systemd_escape(word: &str) -> String {
    let escaped = word.replace('%', "%%").replace('"', "\\\"");
    if word.chars().any(char::is_whitespace) {
        format!("\"{escaped}\"")
    } else {
        escaped
    }
}

/// Writes `contents` via a sibling tempfile + rename so a crash
/// mid-write leaves the previous unit intact.
fn write_atomic(path: &Path, contents: &str) -> Result<(), DaemonError> {
    let map_err = |source| DaemonError::UnitWrite {
        path: path.to_path_buf(),
        source,
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(map_err)?;
    }
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, contents).map_err(map_err)?;
    std::fs::rename(&temporary, path).map_err(map_err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_notify_unit_with_ecosystem_defaults() {
        let unit = ServiceUnit::new("process-managerd", "smearor process manager daemon");
        let text = unit.render(Path::new("/home/u/.cargo/bin/process-managerd"));
        assert!(text.contains("Description=smearor process manager daemon"));
        assert!(text.contains("Type=notify\nNotifyAccess=main"));
        assert!(text.contains("WatchdogSec=30s"));
        assert!(text.contains("TimeoutStopSec=15s"));
        assert!(text.contains("ExecStart=/home/u/.cargo/bin/process-managerd\n"));
        assert!(text.contains("Restart=on-failure\nRestartSec=1s"));
        assert!(text.contains("WantedBy=graphical-session.target"));
    }

    #[test]
    fn render_emits_supplementary_groups() {
        let mut unit = ServiceUnit::new("d", "desc");
        unit.supplementary_groups = vec!["input".to_string(), "uinput".to_string()];
        let text = unit.render(Path::new("/bin/d"));
        assert!(text.contains("SupplementaryGroups=input uinput"));
    }

    #[test]
    fn render_escapes_args_and_specs() {
        let mut unit = ServiceUnit::new("d", "desc");
        unit.exec_args = vec!["--label".to_string(), "a b".to_string(), "100%".to_string()];
        let text = unit.render(Path::new("/bin/d"));
        assert!(text.contains("ExecStart=/bin/d --label \"a b\" 100%"));
    }

    #[test]
    fn unit_path_lands_in_systemd_user() {
        let unit = ServiceUnit::new("mydaemon", "d");
        if let Ok(path) = unit.unit_path() {
            assert!(path.ends_with("systemd/user/mydaemon.service"));
        }
    }
}

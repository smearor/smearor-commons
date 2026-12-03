use std::fmt::Display;

/// The `Restart=` policy of a [`crate::ServiceUnit`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RestartPolicy {
    /// Restart only after a non-clean exit - the daemon default.
    #[default]
    OnFailure,
    /// Restart on every exit, clean or not.
    Always,
    /// Never restart (`Restart=no`).
    Never,
}

impl Display for RestartPolicy {
    /// The systemd `Restart=` value.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::OnFailure => "on-failure",
            Self::Always => "always",
            Self::Never => "no",
        })
    }
}

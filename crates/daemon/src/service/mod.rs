//! systemd user-service installation - render a unit, write it under
//! `systemd/user/`, drive `systemctl --user` for the lifecycle.

mod restart_policy;
mod service_unit;
mod systemctl;

pub use restart_policy::RestartPolicy;
pub use service_unit::ServiceUnit;

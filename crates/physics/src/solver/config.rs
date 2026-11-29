//! [`SolverConfig`] — the solver tuning constants of a `World`.

use crate::AngularVelocity;
use crate::BaumgarteFactor;
use crate::Iterations;
use crate::RestSteps;
use crate::Slop;
use crate::Speed;
use serde::Deserialize;
use serde::Serialize;

/// Solver tuning — [`SolverConfig::default`] covers the board case.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SolverConfig {
    /// Baumgarte correction factor `β` (≈ 0.2) — the penetration
    /// fraction resolved per step.
    pub baumgarte: BaumgarteFactor,
    /// Tolerated rest penetration in units `U` (≈ 0.5) — the jitter
    /// threshold of positional correction.
    pub slop: Slop,
    /// Sequential-impulse iterations per step (≈ 8).
    pub iterations: Iterations,
    /// Rest threshold: the speed (`U` per second) below which a
    /// `Dynamic` body counts as settling.
    pub rest_threshold: Speed,
    /// Rest threshold for angular velocity (rad/s) — a purely
    /// spinning body does not count as resting.
    pub rest_angular_threshold: AngularVelocity,
    /// Steps under the rest thresholds before `resting` is set and the
    /// id lands in [`crate::World::rested`].
    pub rest_steps: RestSteps,
    /// Whether solved joints get the Baumgarte positional pass —
    /// `false` is the hard-joint bypass for consumers that only want
    /// the velocity solve.
    #[serde(default = "default_joint_position_correction")]
    pub joint_position_correction: bool,
}

impl Default for SolverConfig {
    fn default() -> Self {
        Self {
            baumgarte: BaumgarteFactor::new(0.2),
            slop: Slop::new(0.5),
            iterations: Iterations::new(8),
            rest_threshold: Speed::new(2.0),
            rest_angular_threshold: AngularVelocity::new(0.05),
            rest_steps: RestSteps::new(30),
            joint_position_correction: default_joint_position_correction(),
        }
    }
}

/// Snapshots serialized before the flag existed keep the correction on.
fn default_joint_position_correction() -> bool {
    true
}

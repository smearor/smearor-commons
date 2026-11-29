//! Solver internals — pair enumeration, narrowphase and impulse
//! resolution behind [`SolverConfig`] tuning.

mod baumgarte_factor;
mod broad_phase;
mod config;
mod impulse;
mod iterations;
mod narrow_phase;
mod rest_steps;
mod sat;
mod slop;

pub use baumgarte_factor::BaumgarteFactor;
pub use config::SolverConfig;
pub use iterations::Iterations;
pub use rest_steps::RestSteps;
pub use slop::Slop;

pub(crate) use broad_phase::pairs;
pub(crate) use impulse::correct_positions;
pub(crate) use impulse::resolve_velocities;
pub(crate) use narrow_phase::collide;

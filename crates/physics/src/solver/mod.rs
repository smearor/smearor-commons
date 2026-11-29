//! Solver internals — pair enumeration, narrowphase and impulse
//! resolution behind [`SolverConfig`] tuning.

mod baumgarte_factor;
mod broad_phase;
mod config;
mod impulse;
mod iterations;
mod joint_impulse;
mod narrow_phase;
mod rest_steps;
mod sat;
mod slop;
mod solver;
mod warm_seed;

pub use baumgarte_factor::BaumgarteFactor;
pub use config::SolverConfig;
pub use iterations::Iterations;
pub use rest_steps::RestSteps;
pub use slop::Slop;

pub(crate) use broad_phase::BroadPhase;
pub(crate) use joint_impulse::apply_spring_impulses;
pub(crate) use narrow_phase::Collision;
pub(crate) use narrow_phase::collide;
pub(crate) use solver::Solver;
pub(crate) use warm_seed::WarmSeed;

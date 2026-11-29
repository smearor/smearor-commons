//! Solver internals — pair enumeration, narrowphase and impulse
//! resolution behind [`SolverConfig`] tuning.

mod accumulated_impulse;
mod baumgarte_factor;
mod broad_phase;
mod config;
mod constraint_error;
mod effective_mass;
mod impulse;
mod iterations;
mod joint_constraint;
mod joint_impulse;
mod joint_row;
mod joint_row_kind;
mod joint_rows;
mod joint_seed;
mod narrow_phase;
mod rest_steps;
mod row_feature;
mod sat;
mod slop;
mod solver;
mod warm_seed;

pub use baumgarte_factor::BaumgarteFactor;
pub use config::SolverConfig;
pub use iterations::Iterations;
pub use rest_steps::RestSteps;
pub use slop::Slop;

pub(crate) use accumulated_impulse::AccumulatedImpulse;
pub(crate) use broad_phase::BroadPhase;
pub(crate) use constraint_error::ConstraintError;
pub(crate) use effective_mass::EffectiveMass;
pub(crate) use joint_constraint::JointConstraint;
pub(crate) use joint_constraint::build_constraints;
pub(crate) use joint_impulse::apply_row_impulse;
pub(crate) use joint_impulse::apply_spring_impulses;
pub(crate) use joint_row::JointRow;
pub(crate) use joint_row_kind::JointRowKind;
pub(crate) use joint_rows::JointRows;
pub(crate) use joint_seed::JointSeed;
pub(crate) use joint_seed::seed_j;
pub(crate) use narrow_phase::Collision;
pub(crate) use narrow_phase::collide;
pub(crate) use row_feature::RowFeature;
pub(crate) use solver::Solver;
pub(crate) use warm_seed::WarmSeed;

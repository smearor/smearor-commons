//! The `Solver` trait — the sequential-impulse passes a `World` step
//! runs over its [`crate::BodyArena`].

use crate::SolverConfig;
use crate::solver::narrow_phase::Collision;

/// Solver passes over a body store: sequential velocity impulses plus
/// Baumgarte positional correction, driven by the collision set the
/// narrowphase produced for the current step.
pub(crate) trait Solver<U> {
    /// Runs `SolverConfig::iterations` sequential-impulse passes over
    /// `collisions`, updating velocities in place.
    fn resolve_velocities(&mut self, collisions: &[Collision<U>], config: &SolverConfig);

    /// Applies the Baumgarte positional correction pass — pushes
    /// overlapping bodies apart by `β·max(0, depth − slop)`.
    fn correct_positions(&mut self, collisions: &[Collision<U>], config: &SolverConfig);
}

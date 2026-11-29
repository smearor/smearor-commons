//! The `Solver` trait — the sequential-impulse passes a `World` step
//! runs over its [`crate::BodyArena`].

use crate::SolverConfig;
use crate::solver::narrow_phase::Collision;

/// Solver passes over a body store: sequential velocity impulses plus
/// Baumgarte positional correction, driven by the collision set the
/// narrowphase produced for the current step.
pub(crate) trait Solver<U> {
    /// One sequential-impulse pass over `collisions`, updating
    /// velocities in place — `World::step` repeats it up to
    /// `SolverConfig::iterations` times and stops early once a pass
    /// applies nothing.
    fn resolve_velocities(&mut self, collisions: &mut [Collision<U>], config: &SolverConfig) -> bool;

    /// Applies the Baumgarte positional correction pass — pushes
    /// overlapping bodies apart by `β·max(0, depth − slop)`.
    fn correct_positions(&mut self, collisions: &[Collision<U>], config: &SolverConfig);
}

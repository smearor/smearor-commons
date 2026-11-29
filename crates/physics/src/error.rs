//! [`PhysicsError`] — the crate's `thiserror` boundary for
//! construction-time validation failures.

use crate::Mass;
use crate::MomentOfInertia;
use thiserror::Error;

/// Errors from body and collider construction.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum PhysicsError {
    /// A dynamic body needs positive mass and moment of inertia —
    /// `Kinematic`/`Static` bodies carry neither.
    #[error("dynamic body requires positive mass and inertia, got mass {mass}, inertia {inertia}")]
    InvalidMass {
        /// The rejected mass value.
        mass: Mass,
        /// The rejected moment-of-inertia value.
        inertia: MomentOfInertia,
    },

    /// A collider with no spatial extent — a non-positive radius or a
    /// vertex list too short to form a polygon.
    #[error("collider is degenerate: {reason}")]
    DegenerateCollider {
        /// What makes the collider unusable.
        reason: &'static str,
    },

    /// A `Convex` collider whose vertices fail the convexity check —
    /// the SAT solver requires strictly convex shapes (lands in P2).
    #[error("convex collider vertices are not convex")]
    NonConvexCollider,
}

//! [`Mobility`] — the type-state enum carrying the mass invariant.

use crate::InverseInertia;
use crate::InverseMass;
use crate::Mass;
use crate::MomentOfInertia;
use serde::Deserialize;
use serde::Serialize;

/// Mobility and inertia of a body.
///
/// `Dynamic` always carries positive mass and moment of inertia —
/// validated at [`crate::Body::dynamic`], so the enum itself holds the
/// invariant and no `inverse_mass == 0.0` sentinel leaks into the
/// public contract. `Kinematic` and `Static` are impulse-immune.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum Mobility {
    /// Freely simulated — finite mass plus moment of inertia.
    Dynamic {
        /// Mass — only ratios matter in the solver.
        mass: Mass,
        /// Moment of inertia around the body center.
        inertia: MomentOfInertia,
    },
    /// Consumer-driven (finger, dragged card, pinned piece) — pose and
    /// velocity are set via [`crate::World::set_kinematic_state`]; the
    /// body pushes dynamics but impulses never move it.
    Kinematic,
    /// Immovable — walls, table edges.
    Static,
}

impl Mobility {
    /// Whether the body is freely simulated.
    pub const fn is_dynamic(&self) -> bool {
        matches!(self, Self::Dynamic { .. })
    }

    /// `1/m` for `Dynamic` bodies, [`InverseMass::ZERO`] (infinite
    /// mass) otherwise.
    pub(crate) fn inverse_mass(&self) -> InverseMass {
        match self {
            Self::Dynamic { mass, .. } => mass.inverse(),
            _ => InverseMass::ZERO,
        }
    }

    /// `1/I` for `Dynamic` bodies, [`InverseInertia::ZERO`]
    /// otherwise.
    pub(crate) fn inverse_inertia(&self) -> InverseInertia {
        match self {
            Self::Dynamic { inertia, .. } => inertia.inverse(),
            _ => InverseInertia::ZERO,
        }
    }
}

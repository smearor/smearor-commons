//! [`Material`] — the surface-response coefficients of a body.

use crate::Damping;
use crate::Friction;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Fraction;

/// Surface response of a body in a collision.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Material {
    /// Restitution coefficient `0..=1` (`0` plastic, `1` elastic).
    pub restitution: Fraction,
    /// Coulomb friction coefficient `>= 0` — the tangential impulse
    /// cap during contact resolution (lands in P2).
    pub friction: Friction,
    /// Exponential damping rate per second.
    pub damping: Damping,
}

impl Material {
    /// Creates a material from its coefficients.
    pub const fn new(restitution: Fraction, friction: Friction, damping: Damping) -> Self {
        Self {
            restitution,
            friction,
            damping,
        }
    }

    /// Combined restitution of a contact — the `max` rule, so a
    /// bouncy object stays bouncy against a dead one.
    pub fn combined_restitution(a: &Self, b: &Self) -> Fraction {
        a.restitution.max(b.restitution)
    }

    /// Combined friction of a contact — the geometric mean
    /// `sqrt(μa·μb)` (used by tangential resolution in P2).
    pub fn combined_friction(a: &Self, b: &Self) -> Friction {
        Friction::new((a.friction.as_f64() * b.friction.as_f64()).sqrt())
    }
}

impl Default for Material {
    /// Plastic, lightly frictional, undamped — the board default.
    fn default() -> Self {
        Self::new(Fraction::ZERO, Friction::new(0.5), Damping::ZERO)
    }
}

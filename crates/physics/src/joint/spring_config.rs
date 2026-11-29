//! [`SpringConfig`] — the stiffness/damping/rest-length of a
//! [`crate::JointKind::Spring`] joint.

use crate::Mass;
use crate::SpringDamping;
use crate::Stiffness;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Distance;

/// Spring-damper parameters of a [`crate::JointKind::Spring`] joint.
///
/// `rest_length` is a [`Distance`] in the world's units `U`;
/// `stiffness` and `damping` are deliberately sim-internal scalars
/// (force is `k·extension`, impulse `F·dt` — the engine knows no
/// Newtons).
///
/// Stability: the explicit integration keeps `k·dt/m_eff < 2`, where
/// `m_eff` is the pair's effective mass along the anchor line
/// (`1/(invM_a + invM_b)` for central anchors — a `Kinematic`/`Static`
/// endpoint contributes `0` to the inverse-mass sum, i.e. infinite
/// mass). Stiffer springs need a smaller `dt` — substeps like
/// `step(dt/4)` are the documented escape.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct SpringConfig<U = ()> {
    /// Spring constant — force per unit of extension `dist − rest_length`.
    pub stiffness: Stiffness,
    /// Damping coefficient — opposing force per unit of relative
    /// approach velocity along the anchor line.
    pub damping: SpringDamping,
    /// The distance the anchors settle to — `0` targets anchor
    /// coincidence (a wobbling cluster).
    pub rest_length: Distance<U>,
}

impl<U> SpringConfig<U> {
    /// A spring with explicit `stiffness`, `damping` and `rest_length`.
    pub const fn new(stiffness: Stiffness, damping: SpringDamping, rest_length: Distance<U>) -> Self {
        Self {
            stiffness,
            damping,
            rest_length,
        }
    }

    /// A critically damped spring — `c = 2·√(k·m_eff)` for the pair's
    /// effective [`Mass`] `m_eff` along the anchor line, so the joint
    /// settles without oscillating.
    pub fn critically_damped(stiffness: Stiffness, effective_mass: Mass, rest_length: Distance<U>) -> Self {
        Self {
            stiffness,
            damping: SpringDamping::new(2.0 * (stiffness.as_f64() * effective_mass.as_f64()).sqrt()),
            rest_length,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn critically_damped_matches_closed_form() {
        let spring = SpringConfig::<()>::critically_damped(Stiffness::new(10.0), Mass::new(0.5), Distance::new(3.0));
        assert!((spring.damping.as_f64() - 2.0 * (10.0_f64 * 0.5).sqrt()).abs() < 1e-9);
        assert_eq!(spring.stiffness.as_f64(), 10.0);
        assert_eq!(spring.rest_length.as_f64(), 3.0);
    }
}

//! [`JointKind`] — which constraint equations a joint solves.

use crate::SpringConfig;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::RotationRad;

/// Which constraint equations a [`crate::Joint`] solves.
///
/// `Spring` is solved today (explicit impulse pass before the contact
/// iterations); `Rigid`, `Hinge`, `Slide` and `Distance` are declared
/// for serde stability and are inert until the solved-constraint pass
/// of phase MS2 lands — inserting them is valid, they apply no force.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum JointKind<U = ()> {
    /// Spring-damper along the anchor line ([`SpringConfig`]):
    /// distance target `rest_length`, angles free. `rest_length = 0`
    /// targets anchor coincidence.
    Spring(SpringConfig<U>),
    /// Anchors coincident plus fixed relative angle — a weld. The
    /// angle offset is captured at [`crate::World::insert_joint`].
    /// Inert until MS2.
    Rigid,
    /// Anchors coincident, relative angle free — a pivot. Inert until
    /// MS2.
    Hinge,
    /// Anchors free along `axis` (a `body_a`-local direction), distance
    /// perpendicular to it fixed at the captured offset — a rail.
    /// Inert until MS2.
    Slide {
        /// The free direction in `body_a`'s local frame — the frame
        /// rotates with the anchor body.
        axis: RotationRad,
    },
    /// One-sided distance limit — constrains only outside `min..max`,
    /// free inside. The slack-leash primitive. Inert until MS2.
    Distance {
        /// Lower bound — the joint pushes the anchors apart below it.
        min: Distance<U>,
        /// Upper bound — the joint pulls the anchors together above
        /// it.
        max: Distance<U>,
    },
}

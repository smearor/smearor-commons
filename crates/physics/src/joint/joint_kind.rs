//! [`JointKind`] — which constraint equations a joint solves.

use crate::SpringConfig;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::RotationRad;

/// Which constraint equations a [`crate::Joint`] solves.
///
/// `Spring` runs as an explicit impulse pass before the contact
/// iterations (soft by design); `Rigid`, `Hinge`, `Slide` and
/// `Distance` are sequential-impulse constraints solved inside the
/// `iterations` loop alongside contacts, with warm-started
/// accumulators and a Baumgarte positional pass.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub enum JointKind<U = ()> {
    /// Spring-damper along the anchor line ([`SpringConfig`]):
    /// distance target `rest_length`, angles free. `rest_length = 0`
    /// targets anchor coincidence.
    Spring(SpringConfig<U>),
    /// Anchors coincident plus fixed relative angle — a weld. The
    /// angle offset is captured at [`crate::World::insert_joint`].
    Rigid,
    /// Anchors coincident, relative angle free — a pivot.
    Hinge,
    /// Anchors free along `axis` (a `body_a`-local direction), distance
    /// perpendicular to it fixed at the captured offset — a rail.
    Slide {
        /// The free direction in `body_a`'s local frame — the frame
        /// rotates with the anchor body.
        axis: RotationRad,
    },
    /// One-sided distance limit — constrains only outside `min..max`,
    /// free inside. The slack-leash primitive.
    Distance {
        /// Lower bound — the joint pushes the anchors apart below it.
        min: Distance<U>,
        /// Upper bound — the joint pulls the anchors together above
        /// it.
        max: Distance<U>,
    },
}

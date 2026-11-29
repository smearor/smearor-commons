//! [`Contact`] — a narrowphase contact manifold.

use crate::BodyId;
use crate::ContactKind;
use crate::PenetrationDepth;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Vec2;

/// A contact between two bodies — one or two points, no face
/// clipping; card collisions stay single-point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Contact<U = ()> {
    /// The ordered body pair — canonical by `BodyId`, so iteration is
    /// deterministic and each pair appears once.
    pub pair: (BodyId, BodyId),
    /// Lifecycle of the contact.
    pub kind: ContactKind,
    /// Contact normal, pointing from `pair.0` toward `pair.1`.
    pub normal: Vec2<U>,
    /// Contact points in world space.
    pub points: Vec<Vec2<U>>,
    /// Penetration depth in units `U`.
    pub depth: PenetrationDepth,
}

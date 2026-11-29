//! [`Joint`] — a constraint binding two bodies through body-local
//! anchor points.

use crate::BodyId;
use crate::JointKind;
use crate::World;
use crate::joint::JointCapture;
use serde::Deserialize;
use serde::Serialize;
use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Vec2;

/// A constraint binding two bodies through local anchor points.
///
/// `Spring` pulls the anchors toward `rest_length` with spring-damper
/// force applied at the anchor points — linear *and* angular response
/// (torque via lever, `apply_impulse_at` gives it for free). `Rigid`
/// holds them coincident *and* fixes the relative angle; `Hinge`
/// coincident, angle free; `Slide` constrains the relative pose to one
/// axis; `Distance` only constrains outside a `min..max` band — the
/// slack leash.
///
/// Joints are first-class world objects: [`World::insert_joint`]
/// returns a stable [`crate::JointId`] and
/// [`World::remove`] of an endpoint removes the joint with it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Joint<U = ()> {
    /// First endpoint body.
    pub body_a: BodyId,
    /// Anchor on `body_a`, in its local (unrotated) frame.
    pub anchor_a: Vec2<U>,
    /// Second endpoint body.
    pub body_b: BodyId,
    /// Anchor on `body_b`, in its local frame.
    pub anchor_b: Vec2<U>,
    /// Whether the joined bodies may still collide — `false`
    /// (default) filters the pair out of the narrowphase, otherwise
    /// the contact solver fights the constraint every step. `true` is
    /// the exception for e.g. spaced rope links that should still
    /// touch.
    pub collide_connected: bool,
    /// Which constraint equations the joint solves.
    pub kind: JointKind<U>,
    /// Pose offsets captured at [`World::insert_joint`] — the
    /// lock targets of `Rigid`/`Slide` (MS2), serialized so a snapshot
    /// keeps them.
    pub(crate) captured: JointCapture<U>,
}

impl<U> Joint<U> {
    /// A joint between `body_a` and `body_b` at their local anchors —
    /// `collide_connected` defaults to `false` (the pair drops out of
    /// the narrowphase).
    pub fn new(body_a: BodyId, anchor_a: Vec2<U>, body_b: BodyId, anchor_b: Vec2<U>, kind: JointKind<U>) -> Self {
        Self {
            body_a,
            anchor_a,
            body_b,
            anchor_b,
            collide_connected: false,
            kind,
            captured: JointCapture::ZERO,
        }
    }

    /// The world-space distance between the anchors in `world` —
    /// `None` when an endpoint body id is stale (the joint survives
    /// endpoint removal only until `World::remove` collects it).
    /// Tear-off and strain policies read this: a leash beyond its
    /// threshold is the consumer's signal to cut.
    pub fn world_distance(&self, world: &World<U>) -> Option<Distance<U>>
    where
        U: Copy,
    {
        let body_a = world.body(self.body_a)?;
        let body_b = world.body(self.body_b)?;
        let world_a = body_a.position + self.anchor_a.rotated(body_a.angle);
        let world_b = body_b.position + self.anchor_b.rotated(body_b.angle);
        Some(Distance::new((world_b - world_a).magnitude_f64()))
    }
}

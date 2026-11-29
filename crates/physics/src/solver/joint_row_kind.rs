//! [`JointRowKind`] — the constraint-equation shape of a
//! [`JointRow`].

use smearor_commons_geometry::Vec2;

/// The constraint-equation shape of one [`JointRow`] — a linear
/// equality along an axis at the anchor levers, or a pure angular
/// equality on the bodies' relative rotation.
#[derive(Debug, Clone, Copy)]
pub(crate) enum JointRowKind<U> {
    /// A linear equality along `axis` — the relative velocity of the
    /// anchors projected on the axis is driven to zero. `radius_a`/
    /// `radius_b` are the anchor levers from each body center, sampled
    /// at setup. `one_sided` rows (`Distance` outside its band) clamp
    /// the accumulated impulse `>= 0` and only bite while the pair
    /// approaches on the axis — the contact pattern, never pulling
    /// where the band is free.
    Linear {
        /// The row's world-space direction — `a→b` anchor line, `Slide`
        /// axis normal or flipped for the `min` violation side.
        axis: Vec2<U>,
        /// Anchor offset from `body_a`'s center at setup.
        radius_a: Vec2<U>,
        /// Anchor offset from `body_b`'s center at setup.
        radius_b: Vec2<U>,
        /// Whether the impulse only pushes one way (`Distance`) or may
        /// pull too (`Hinge`/`Rigid`/`Slide` equalities).
        one_sided: bool,
    },
    /// An angular equality — the relative angular velocity is driven
    /// to zero against the captured angle offset. The effective mass
    /// is `invI_a + invI_b`; no lever terms.
    Angular,
}

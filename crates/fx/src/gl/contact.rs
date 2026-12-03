//! `ContactEvent` - the generic surface-interaction currency of
//! GL effects.
//!
//! Positions are normalized to the surface (`0.0..1.0` -
//! [`Vec2`]`<(), Fraction>`): consumers map their domain events
//! (millimeters, pixels, tablet coords) at the boundary so effects
//! stay unit-free.

use crate::gl::ContactKind;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Vec2;

/// One interaction the surface drained since the last tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContactEvent {
    /// What happened.
    pub kind: ContactKind,
    /// Where it happened, normalized to the surface.
    pub position: Vec2<(), Fraction>,
}

//! [`TextRing`] - the circle a curved text runs on.

use smearor_commons_geometry::Distance;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;

/// The circle a curved text runs on - center, radius and the arc
/// angle the run centers on.
#[derive(Debug, Clone, Copy)]
pub struct TextRing {
    /// The circle's midpoint.
    pub center: Vec2<Pixels>,
    /// The circle's radius.
    pub radius: Distance<Pixels>,
    /// The arc angle the text centers on.
    pub at: RotationRad,
}

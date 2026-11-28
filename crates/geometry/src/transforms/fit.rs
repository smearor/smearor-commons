//! A declared fit transform - uniform scale plus translation that
//! places a logical child extent inside a parent area.
//!
//! [`FitTransform`] is the *declared* counterpart of the *fitted*
//! [`crate::SimilarityTransform`]/[`crate::RigidTransform`]: instead
//! of solving a transform from point correspondences, the author
//! states how a child should sit inside its parent - letterboxed via
//! [`FitTransform::centered`] or origin-pinned via
//! [`FitTransform::top_left`] - and maps points in both directions.
//! Embedding a scaled drawing surface into a GTK drawing area is the
//! canonical consumer: `to_parent` yields the draw offset, `to_child`
//! routes pointer input back into logical coordinates.

use crate::Pixels;
use crate::ScaleFactor;
use crate::Size;
use crate::Vec2;

/// Uniform scale plus translation mapping child (logical) coordinates
/// into parent (widget) coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FitTransform {
    /// The logical→parent scale.
    pub scale: ScaleFactor,
    /// The child's origin in parent coordinates.
    pub offset: Vec2<Pixels>,
}

impl FitTransform {
    /// Pins the child to the parent's origin at `scale`.
    pub const fn top_left(scale: ScaleFactor) -> Self {
        Self {
            scale,
            offset: Vec2::<Pixels>::new(0.0, 0.0),
        }
    }

    /// Centers the scaled `child` inside `parent`. When the scaled
    /// child exceeds the parent on an axis, that axis is pinned to the
    /// origin (top-left crop) rather than clipping negative space.
    pub fn centered(child: Size<f64>, parent: Size<f64>, scale: ScaleFactor) -> Self {
        let offset = Vec2::<Pixels>::new(((parent.x - child.x * scale.as_f64()) / 2.0).max(0.0), ((parent.y - child.y * scale.as_f64()) / 2.0).max(0.0));
        Self { scale, offset }
    }

    /// Maps a parent point into child (logical) coordinates.
    pub fn to_child(&self, point: Vec2<Pixels>) -> Vec2<Pixels> {
        Vec2::<Pixels>::new((point.x - self.offset.x) / self.scale.as_f64(), (point.y - self.offset.y) / self.scale.as_f64())
    }

    /// Maps a child (logical) point into parent coordinates.
    pub fn to_parent(&self, point: Vec2<Pixels>) -> Vec2<Pixels> {
        Vec2::<Pixels>::new(point.x * self.scale.as_f64() + self.offset.x, point.y * self.scale.as_f64() + self.offset.y)
    }

    /// The child's extent in parent coordinates.
    pub fn parent_size(&self, child: Size<f64>) -> Size<f64> {
        Size::new(child.x * self.scale.as_f64(), child.y * self.scale.as_f64())
    }
}

#[cfg(test)]
mod tests {
    use super::FitTransform;
    use crate::Pixels;
    use crate::ScaleFactor;
    use crate::Size;
    use crate::Vec2;

    #[test]
    fn centered_letterboxes_and_roundtrips() {
        let fit = FitTransform::centered(Size::new(100.0, 50.0), Size::new(200.0, 100.0), ScaleFactor::ONE);
        assert_eq!(fit.offset, Vec2::<Pixels>::new(50.0, 25.0));
        let parent = fit.to_parent(Vec2::<Pixels>::new(10.0, 20.0));
        assert_eq!(parent, Vec2::<Pixels>::new(60.0, 45.0));
        assert_eq!(fit.to_child(parent), Vec2::<Pixels>::new(10.0, 20.0));
    }

    #[test]
    fn centered_pins_origin_when_child_overflows() {
        let fit = FitTransform::centered(Size::new(300.0, 200.0), Size::new(200.0, 100.0), ScaleFactor::ONE);
        assert_eq!(fit.offset, Vec2::<Pixels>::new(0.0, 0.0));
    }

    #[test]
    fn scale_applies_to_points_and_extent() {
        let fit = FitTransform::centered(Size::new(100.0, 100.0), Size::new(400.0, 400.0), ScaleFactor::new(2.0));
        assert_eq!(fit.offset, Vec2::<Pixels>::new(100.0, 100.0));
        assert_eq!(fit.to_parent(Vec2::<Pixels>::new(50.0, 50.0)), Vec2::<Pixels>::new(200.0, 200.0));
        assert_eq!(fit.parent_size(Size::new(100.0, 100.0)), Size::new(200.0, 200.0));
        let roundtrip = fit.to_child(Vec2::<Pixels>::new(200.0, 200.0));
        assert_eq!(roundtrip, Vec2::<Pixels>::new(50.0, 50.0));
    }
}

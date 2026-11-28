//! Internal helpers partitioning a [`Rect`] into equal segments.
//!
//! Shared by [`Meter`](crate::Meter)-style indicators and the
//! `SegmentedControl`/`Stepper` controls — segment splitting must
//! have exactly one implementation.

use crate::ops::widget::Orientation;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;

/// The `count` equal rects partitioning `bounds` along `orientation`,
/// separated by `gap` pixels. Returns an empty vec for `count == 0`
/// or degenerate bounds.
pub(crate) fn segment_rects(bounds: Rect<Pixels>, orientation: Orientation, count: usize, gap: Pixels<f32>) -> Vec<Rect<Pixels>> {
    if count == 0 {
        return Vec::new();
    }
    let count = count as f64;
    let gap = f64::from(gap.0);
    let (main, cross) = match orientation {
        Orientation::Horizontal => (bounds.size.x, bounds.size.y),
        Orientation::Vertical => (bounds.size.y, bounds.size.x),
    };
    let segment = (main - gap * (count - 1.0)) / count;
    if segment <= 0.0 || cross <= 0.0 {
        return Vec::new();
    }
    (0..count as usize)
        .map(|i| {
            let offset = i as f64 * (segment + gap);
            match orientation {
                Orientation::Horizontal => Rect::new(bounds.min + Vec2::<Pixels>::new(offset, 0.0), Vec2::<Pixels>::new(segment, cross)),
                Orientation::Vertical => Rect::new(bounds.min + Vec2::<Pixels>::new(0.0, offset), Vec2::<Pixels>::new(cross, segment)),
            }
        })
        .collect()
}

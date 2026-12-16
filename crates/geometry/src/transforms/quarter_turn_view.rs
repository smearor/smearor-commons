//! `QuarterTurnView` — the mapping between a quarter-turned content
//! space and the drawing surface.
//!
//! A rotatable table or board keeps its simulation and rendering in
//! one fixed *content* frame (e.g. landscape with the goals on the
//! short edges) while the surface may show it turned by any
//! [`QuarterTurn`]: `Deg90`/`Deg270` puts the content on the long
//! edges for players sitting at the short sides of a physical table.
//! [`QuarterTurnView::content_size`] gives the extent the content
//! lays out on, [`QuarterTurnView::to_content`] maps a surface input
//! point into content coordinates and the feature-gated
//! [`QuarterTurnView::cairo_transform`]/[`QuarterTurnView::gsk_transform`]
//! rotate a drawing backend the same way, so content code stays
//! orientation-free.

#[cfg(feature = "cairo")]
use cairo::Context;
#[cfg(feature = "gtk4")]
use gtk4::gsk::Transform;

use crate::Pixels;
use crate::QuarterTurn;
use crate::Rect;
use crate::Vec2;

/// The orientation-aware bridge between surface pixels and the
/// content coordinate space — see the module docs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuarterTurnView {
    /// How the content frame is turned on the surface.
    orientation: QuarterTurn,
    /// The surface extent in screen pixels.
    surface: Vec2<Pixels>,
}

impl QuarterTurnView {
    /// A view of `surface` turned by `orientation`.
    pub fn new(orientation: QuarterTurn, surface: Vec2<Pixels>) -> Self {
        Self { orientation, surface }
    }

    /// The turn that lays the content's long axis along the
    /// surface's long side - landscape on wide screens, portrait on
    /// tall ones.
    pub fn fit_orientation(surface: Vec2<Pixels>) -> QuarterTurn {
        if surface.x >= surface.y { QuarterTurn::Deg0 } else { QuarterTurn::Deg90 }
    }

    /// The surface extent in screen pixels.
    pub fn surface_size(&self) -> Vec2<Pixels> {
        self.surface
    }

    /// The content-space extent: `surface` with swapped axes when
    /// the turn swaps them - the size the content simulation and
    /// layout resolve against.
    pub fn content_size(&self) -> Vec2<Pixels> {
        if self.orientation.swaps_axes() {
            Vec2::new(self.surface.y, self.surface.x)
        } else {
            self.surface
        }
    }

    /// A surface-space point mapped into content coordinates - the
    /// input direction (touch positions, pointer hits).
    pub fn to_content(self, point: Vec2<Pixels>) -> Vec2<Pixels> {
        self.orientation.inverse().apply(point, self.surface)
    }

    /// A content-space point mapped into surface coordinates - the
    /// inverse of [`Self::to_content`].
    pub fn to_surface(self, point: Vec2<Pixels>) -> Vec2<Pixels> {
        self.orientation.apply(point, self.content_size())
    }

    /// The surface-space bounding box of a content-space rect - a
    /// damage region. A quarter turn maps the four corners; the
    /// bounding box covers them.
    pub fn to_surface_rect(self, rect: Rect<Pixels>) -> Rect<Pixels> {
        let corners = [
            Vec2::new(rect.min.x, rect.min.y),
            Vec2::new(rect.max().x, rect.min.y),
            Vec2::new(rect.min.x, rect.max().y),
            Vec2::new(rect.max().x, rect.max().y),
        ];
        let mut min = Vec2::<Pixels>::new(f64::MAX, f64::MAX);
        let mut max = Vec2::<Pixels>::new(f64::MIN, f64::MIN);
        for corner in corners {
            let p = self.to_surface(corner);
            min.x = min.x.min(p.x);
            min.y = min.y.min(p.y);
            max.x = max.x.max(p.x);
            max.y = max.y.max(p.y);
        }
        Rect::from_xywh(min.x, min.y, max.x - min.x, max.y - min.y)
    }

    /// The same content->surface mapping as a GSK transform - the
    /// `TransformNode` a rotated node list rides, mirroring
    /// [`Self::cairo_transform`] exactly (`Deg0` is the identity).
    #[cfg(feature = "gtk4")]
    pub fn gsk_transform(&self) -> Transform {
        if self.orientation == QuarterTurn::Deg0 {
            return Transform::new();
        }
        let content = self.content_size();
        Transform::new()
            .translate(&gtk4::graphene::Point::new(self.surface.x as f32 / 2.0, self.surface.y as f32 / 2.0))
            .rotate(-self.orientation.to_rotation_rad().to_degrees() as f32)
            .translate(&gtk4::graphene::Point::new(-content.x as f32 / 2.0, -content.y as f32 / 2.0))
    }

    /// Rotates `ctx` so content-space drawing lands turned on the
    /// surface - the exact inverse of [`Self::to_content`].
    #[cfg(feature = "cairo")]
    pub fn cairo_transform(&self, ctx: &Context) {
        if self.orientation == QuarterTurn::Deg0 {
            return;
        }
        ctx.translate(self.surface.x / 2.0, self.surface.y / 2.0);
        ctx.rotate(-self.orientation.to_rotation_rad().as_f64());
        let content = self.content_size();
        ctx.translate(-content.x / 2.0, -content.y / 2.0);
    }
}

#[cfg(test)]
mod tests {
    use super::QuarterTurnView;
    use crate::Pixels;
    use crate::QuarterTurn;
    use crate::Vec2;

    const SURFACE: Vec2<Pixels> = Vec2::new(1600.0, 900.0);

    #[test]
    fn fit_orientation_follows_the_long_side() {
        assert_eq!(QuarterTurnView::fit_orientation(SURFACE), QuarterTurn::Deg0);
        assert_eq!(QuarterTurnView::fit_orientation(Vec2::new(900.0, 1600.0)), QuarterTurn::Deg90);
        assert_eq!(QuarterTurnView::fit_orientation(Vec2::new(1024.0, 1024.0)), QuarterTurn::Deg0);
    }

    #[test]
    fn landscape_keeps_surface_geometry() {
        let view = QuarterTurnView::new(QuarterTurn::Deg0, SURFACE);
        assert_eq!(view.content_size(), SURFACE);
        assert_eq!(view.to_content(Vec2::new(10.0, 20.0)), Vec2::new(10.0, 20.0));
    }

    #[test]
    fn portrait_swaps_the_content_extent() {
        let view = QuarterTurnView::new(QuarterTurn::Deg90, SURFACE);
        assert_eq!(view.content_size(), Vec2::new(900.0, 1600.0));
    }

    #[test]
    fn portrait_maps_surface_points_into_content_space() {
        let view = QuarterTurnView::new(QuarterTurn::Deg90, SURFACE);
        assert_eq!(view.to_content(Vec2::ZERO), Vec2::new(900.0, 0.0));
        assert_eq!(view.to_content(SURFACE), Vec2::new(0.0, 1600.0));
        assert_eq!(view.to_content(Vec2::new(800.0, 450.0)), Vec2::new(450.0, 800.0));
    }

    #[test]
    fn to_surface_round_trips_to_content_for_every_turn() {
        let point = Vec2::<Pixels>::new(333.0, 777.0);
        for turn in [QuarterTurn::Deg0, QuarterTurn::Deg90, QuarterTurn::Deg180, QuarterTurn::Deg270] {
            let view = QuarterTurnView::new(turn, Vec2::new(1920.0, 1080.0));
            let widget = view.to_surface(point);
            let back = view.to_content(widget);
            assert!((back.x - point.x).abs() < 1e-9 && (back.y - point.y).abs() < 1e-9, "{turn:?}");
        }
    }

    #[test]
    fn to_surface_rect_covers_the_turned_corners() {
        let view = QuarterTurnView::new(QuarterTurn::Deg90, SURFACE);
        let rect = crate::Rect::from_xywh(100.0, 200.0, 300.0, 400.0);
        let mapped = view.to_surface_rect(rect);
        // Every content corner's surface image lands inside the box.
        for corner in [
            Vec2::new(rect.min.x, rect.min.y),
            Vec2::new(rect.max().x, rect.min.y),
            Vec2::new(rect.min.x, rect.max().y),
            Vec2::new(rect.max().x, rect.max().y),
        ] {
            assert!(mapped.contains(&view.to_surface(corner)));
        }
        // Mapping the box's corners back yields the original rect.
        let back = [
            mapped.min,
            Vec2::new(mapped.max().x, mapped.min.y),
            Vec2::new(mapped.min.x, mapped.max().y),
            mapped.max(),
        ]
        .map(|corner| view.to_content(corner));
        let min_x = back.iter().map(|p| p.x).fold(f64::MAX, f64::min);
        let max_x = back.iter().map(|p| p.x).fold(f64::MIN, f64::max);
        let min_y = back.iter().map(|p| p.y).fold(f64::MAX, f64::min);
        let max_y = back.iter().map(|p| p.y).fold(f64::MIN, f64::max);
        assert!((min_x - rect.min.x).abs() < 1e-9 && (min_y - rect.min.y).abs() < 1e-9);
        assert!((max_x - rect.max().x).abs() < 1e-9 && (max_y - rect.max().y).abs() < 1e-9);
    }
}

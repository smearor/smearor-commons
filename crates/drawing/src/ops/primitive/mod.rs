//! The [`DrawPrimitiveOps`] capability trait and its draw specs.

mod cap;
mod fill_bezier;
mod fill_circle;
mod fill_polygon;
mod fill_rect;
mod fill_sector;
mod fill_sectors;
mod stroke_arc;
mod stroke_bezier;
mod stroke_circle;
mod stroke_polygon;
mod stroke_polyline;
mod stroke_rect;
mod stroke_sector;
mod stroke_sectors;

pub use cap::Cap;
pub use fill_bezier::FillBezier;
pub use fill_circle::FillCircle;
pub use fill_polygon::FillPolygon;
pub use fill_rect::FillRect;
pub use fill_sector::FillSector;
pub use fill_sectors::FillSectors;
pub use stroke_arc::StrokeArc;
pub use stroke_bezier::BEZIER_SUBDIVISIONS;
pub use stroke_bezier::StrokeBezier;
pub use stroke_circle::StrokeCircle;
pub use stroke_polygon::StrokePolygon;
pub use stroke_polyline::StrokePolyline;
pub use stroke_rect::StrokeRect;
pub use stroke_sector::StrokeSector;
pub use stroke_sectors::StrokeSectors;

use crate::ops::DrawBackend;
use smearor_commons_color::Color;

/// Primitive surface operations: background fills plus the highlight
/// primitives harvested from consumer code — rect fills, ring strokes and
/// dots over `Rect`/`Circle` geometry.
///
/// The methods only write the declared pixel area; row padding and memory
/// beyond the view extent stay untouched. `alpha` composes with the
/// color's own alpha channel; the rendered result is source-over blended
/// onto existing pixels, matching what a cairo backend produces with
/// `set_source_rgba` + `fill`.
pub trait DrawPrimitiveOps: DrawBackend {
    /// Fill the entire view with a solid background color.
    fn fill_background(&mut self, color: impl Into<Color<f64>>) -> Result<(), Self::Error>;

    /// Fill `spec`'s rect (chess `fill_highlight` lineage — square
    /// flashes, selection overlays).
    fn fill_rect(&mut self, spec: FillRect) -> Result<(), Self::Error>;

    /// Stroke `spec`'s rect outline (chess `ring_highlight` lineage —
    /// centered on the path edge; the consumer computes any inset policy
    /// itself).
    fn stroke_rect(&mut self, spec: StrokeRect) -> Result<(), Self::Error>;

    /// Fill `spec`'s circle (chess `target_dot` lineage — legal-target
    /// dots, indicators).
    fn fill_circle(&mut self, spec: FillCircle) -> Result<(), Self::Error>;

    /// Stroke `spec`'s circle outline, centered on the radius (hub
    /// rings, badge borders, orbit paths).
    fn stroke_circle(&mut self, spec: StrokeCircle) -> Result<(), Self::Error>;

    /// Stroke the `arc` interval of `spec`'s rim (level bars,
    /// progress rings) - `cap` styles the open ends.
    fn stroke_arc(&mut self, spec: StrokeArc) -> Result<(), Self::Error>;

    /// Fill `spec`'s polygon, even-odd (gamut outlines, Ostwald/NCS
    /// triangle cells).
    fn fill_polygon(&mut self, spec: FillPolygon) -> Result<(), Self::Error>;

    /// Stroke `spec`'s closed polygon ring with a joined seam -
    /// `close_path` semantics (dice faces, chip borders).
    fn stroke_polygon(&mut self, spec: StrokePolygon) -> Result<(), Self::Error>;

    /// Stroke `spec`'s polyline segments — the path stays open
    /// (spectral and Planckian loci, wireframe edges).
    fn stroke_polyline(&mut self, spec: StrokePolyline) -> Result<(), Self::Error>;

    /// Stroke `spec`'s bezier curve — `points` evaluated by de
    /// Casteljau (2 = line, 3 = quadratic, 4 = cubic). The default
    /// flattens via [`StrokeBezier::flatten`] to
    /// [`stroke_polyline`](Self::stroke_polyline); backends may
    /// override for native curve fidelity.
    fn stroke_bezier(&mut self, spec: StrokeBezier) -> Result<(), Self::Error> {
        if spec.points.len() < 2 {
            return Ok(());
        }
        self.stroke_polyline(StrokePolyline::new(spec.flatten(BEZIER_SUBDIVISIONS), spec.color, spec.line_width, spec.alpha).with_cap(spec.cap))
    }

    /// Fill `spec`'s bezier outline — `start` plus chained
    /// `segments` (each segment's points are controls ending with
    /// its end: 1 = line, 2 = quadratic, 3 = cubic), the path closes
    /// implicitly. The default flattens via [`FillBezier::flatten`]
    /// to [`fill_polygon`](Self::fill_polygon); backends may
    /// override for native curve fidelity.
    fn fill_bezier(&mut self, spec: FillBezier) -> Result<(), Self::Error> {
        let polygon = spec.flatten(BEZIER_SUBDIVISIONS);
        if polygon.0.len() < 3 {
            return Ok(());
        }
        self.fill_polygon(FillPolygon::new(polygon, spec.color, spec.alpha))
    }

    /// Fill `spec`'s annulus sector (pie-ring pieces: color-wheel
    /// wedges, fan chips).
    fn fill_sector(&mut self, spec: FillSector) -> Result<(), Self::Error>;

    /// Stroke `spec`'s annulus-sector outline - the closed boundary
    /// matching [`fill_sector`](Self::fill_sector)'s shape (hovered
    /// wedge outlines, selected pieces).
    fn stroke_sector(&mut self, spec: StrokeSector) -> Result<(), Self::Error>;

    /// Stroke `spec`'s sector band - the batch twin of
    /// [`fill_sectors`](Self::fill_sectors): `count` sector outlines
    /// partitioning `spec.arc`, cycling `spec.colors`. The default
    /// loops [`stroke_sector`](Self::stroke_sector) over
    /// [`Arc::segments`]; backends may override for a fused pass.
    fn stroke_sectors(&mut self, spec: StrokeSectors) -> Result<(), Self::Error> {
        if spec.colors.is_empty() {
            return Ok(());
        }
        for (index, arc) in spec.arc.segments(spec.count, spec.gap).iter().enumerate() {
            self.stroke_sector(StrokeSector::new(spec.annulus, *arc, spec.colors[index % spec.colors.len()], spec.line_width, spec.alpha))?;
        }
        Ok(())
    }

    /// Fill `spec`'s sector band - `count` sectors partitioning
    /// `spec.arc`, cycling `spec.colors` (lifebuoys, donut fills, dial
    /// segments). The default loops [`fill_sector`](Self::fill_sector)
    /// over [`Arc::segments`]; backends may override for a fused pass.
    fn fill_sectors(&mut self, spec: FillSectors) -> Result<(), Self::Error> {
        if spec.colors.is_empty() {
            return Ok(());
        }
        for (index, arc) in spec.arc.segments(spec.count, spec.gap).iter().enumerate() {
            self.fill_sector(FillSector::new(spec.annulus, *arc, spec.colors[index % spec.colors.len()], spec.alpha))?;
        }
        Ok(())
    }
}

impl<T: DrawPrimitiveOps + ?Sized> DrawPrimitiveOps for &mut T {
    fn fill_background(&mut self, color: impl Into<Color<f64>>) -> Result<(), Self::Error> {
        (**self).fill_background(color)
    }

    fn fill_rect(&mut self, spec: FillRect) -> Result<(), Self::Error> {
        (**self).fill_rect(spec)
    }

    fn stroke_rect(&mut self, spec: StrokeRect) -> Result<(), Self::Error> {
        (**self).stroke_rect(spec)
    }

    fn fill_circle(&mut self, spec: FillCircle) -> Result<(), Self::Error> {
        (**self).fill_circle(spec)
    }

    fn stroke_circle(&mut self, spec: StrokeCircle) -> Result<(), Self::Error> {
        (**self).stroke_circle(spec)
    }

    fn stroke_arc(&mut self, spec: StrokeArc) -> Result<(), Self::Error> {
        (**self).stroke_arc(spec)
    }

    fn fill_polygon(&mut self, spec: FillPolygon) -> Result<(), Self::Error> {
        (**self).fill_polygon(spec)
    }

    fn stroke_polygon(&mut self, spec: StrokePolygon) -> Result<(), Self::Error> {
        (**self).stroke_polygon(spec)
    }

    fn stroke_polyline(&mut self, spec: StrokePolyline) -> Result<(), Self::Error> {
        (**self).stroke_polyline(spec)
    }

    fn stroke_bezier(&mut self, spec: StrokeBezier) -> Result<(), Self::Error> {
        (**self).stroke_bezier(spec)
    }

    fn fill_bezier(&mut self, spec: FillBezier) -> Result<(), Self::Error> {
        (**self).fill_bezier(spec)
    }

    fn fill_sector(&mut self, spec: FillSector) -> Result<(), Self::Error> {
        (**self).fill_sector(spec)
    }

    fn stroke_sector(&mut self, spec: StrokeSector) -> Result<(), Self::Error> {
        (**self).stroke_sector(spec)
    }

    fn stroke_sectors(&mut self, spec: StrokeSectors) -> Result<(), Self::Error> {
        (**self).stroke_sectors(spec)
    }

    fn fill_sectors(&mut self, spec: FillSectors) -> Result<(), Self::Error> {
        (**self).fill_sectors(spec)
    }
}

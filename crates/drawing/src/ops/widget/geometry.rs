//! Shared geometry/text helpers for the widget default compositions.

use ab_glyph::Font;
use ab_glyph::FontVec;
use ab_glyph::PxScale;
use ab_glyph::ScaleFont;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Polygon;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;
use std::f64::consts::FRAC_PI_2;
use std::f64::consts::PI;

/// Corner-sample count per rounded corner — a documented faceting
/// approximation; the raster target has no true round joins.
const CORNER_SEGMENTS: usize = 4;

/// Faceted approximation of a rounded rect as a convex
/// [`Polygon`] — the raster-side counterpart of cairo's
/// `rounded_rect_path`. `corner_radius` clamps to half the shorter
/// side; a degenerate rect yields an empty polygon.
pub(crate) fn rounded_rect_polygon(bounds: Rect<Pixels>, corner_radius: f64) -> Polygon<Pixels> {
    let radius = corner_radius.min(bounds.width() / 2.0).min(bounds.height() / 2.0).max(0.0);
    let mut points = Vec::with_capacity(4 * (CORNER_SEGMENTS + 1));
    if radius <= 0.0 || bounds.is_degenerate() {
        return Polygon::new(points);
    }
    let (min, max) = (bounds.min, bounds.max());
    // Corner arcs in y-down space, each sweeping a quarter turn.
    for (cx, cy, start) in [
        (min.x + radius, min.y + radius, PI),             // top-left
        (max.x - radius, min.y + radius, PI + FRAC_PI_2), // top-right
        (max.x - radius, max.y - radius, 0.0),            // bottom-right
        (min.x + radius, max.y - radius, FRAC_PI_2),      // bottom-left
    ] {
        for step in 0..=CORNER_SEGMENTS {
            let angle = start + FRAC_PI_2 * step as f64 / CORNER_SEGMENTS as f64;
            points.push(Vec2::<Pixels>::new(cx + radius * angle.cos(), cy + radius * angle.sin()));
        }
    }
    Polygon::new(points)
}

/// Advance-width estimate for `text` at `font_size`: real metrics
/// via `ab_glyph` advances when a font is present, the bitmap
/// fallback's `0.6 * size` cell estimate otherwise — the same
/// heuristic the raster `draw_text` layout uses.
pub(crate) fn text_width_estimate(text: &str, font: Option<&FontVec>, font_size: f32) -> f32 {
    match font {
        Some(font) => {
            let scaled = font.as_scaled(PxScale::from(font_size));
            text.chars().map(|c| scaled.h_advance(font.glyph_id(c))).sum()
        }
        None => text.chars().count() as f32 * font_size * 0.6,
    }
}

/// Baseline pen position that visually centers `text` horizontally on
/// `center_x`, with the baseline placed a descender-height below the
/// rect's vertical center.
pub(crate) fn centered_pen(center: Vec2<Pixels>, text: &str, font: Option<&FontVec>, font_size: f32) -> Vec2<Pixels, f32> {
    let width = text_width_estimate(text, font, font_size);
    Vec2::<Pixels, f32>::new((center.x - f64::from(width) / 2.0) as f32, (center.y as f32) + font_size * 0.35)
}

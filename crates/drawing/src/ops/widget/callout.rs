//! The [`Callout`] spec — a labeled bubble with a stem pointing at
//! its subject.

use crate::ops::ControlState;
use crate::ops::StemSide;
use ab_glyph::FontVec;
use smearor_commons_color::Color;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Polygon;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;

/// A speech-bubble surface: rounded `bounds` for the `label` plus a
/// triangular stem connecting the facing edge to `tip`. The stem
/// side derives from the dominant axis delta between the bounds
/// center and `tip` — no layout dependency, [`Callout::stem_side`]
/// is the single source for rendering and tests.
#[derive(Debug, Clone, Copy)]
pub struct Callout<'a> {
    /// Bounding box of the bubble body (stem excluded).
    pub bounds: Rect<Pixels>,
    /// The point the stem aims at — typically the control or element
    /// being annotated.
    pub tip: Vec2<Pixels>,
    /// Bubble text; an empty string renders the plain bubble.
    pub label: &'a str,
    /// Label font; `None` falls back to the backend's built-in font.
    pub font: Option<&'a FontVec>,
    /// Interaction state driving the derived colors.
    pub state: ControlState,
    /// The one mandatory color slot — bubble and ink derive from it.
    pub accent: Color<f64>,
    /// Corner radius of the bubble; `0` draws a sharp rectangle.
    pub corner_radius: Pixels<f32>,
}

impl<'a> Callout<'a> {
    /// Creates a callout bubble pointing at `tip`.
    pub fn new(bounds: Rect<Pixels>, tip: Vec2<Pixels>, label: &'a str, state: ControlState, accent: Color<f64>) -> Self {
        Self {
            bounds,
            tip,
            label,
            font: None,
            state,
            accent,
            corner_radius: Pixels::new(6.0),
        }
    }

    /// Sets the label font.
    pub fn with_font(mut self, font: &'a FontVec) -> Self {
        self.font = Some(font);
        self
    }

    /// Rounds the bubble corners to `radius` pixels.
    pub fn with_corner_radius(mut self, radius: Pixels<f32>) -> Self {
        self.corner_radius = radius;
        self
    }

    /// The edge the stem leaves through — the dominant axis delta
    /// from the bounds center to `tip`; ties resolve vertically.
    pub fn stem_side(&self) -> StemSide {
        let center = self.bounds.center();
        let (dx, dy) = (self.tip.x - center.x, self.tip.y - center.y);
        if dy.abs() >= dx.abs() {
            if dy >= 0.0 { StemSide::Bottom } else { StemSide::Top }
        } else if dx >= 0.0 {
            StemSide::Right
        } else {
            StemSide::Left
        }
    }

    /// The stem triangle: its base sits centered on the facing edge
    /// at `base/2` of the cross extent, apex at `tip`.
    pub fn stem_polygon(&self) -> Polygon<Pixels> {
        let (min, max) = (self.bounds.min, self.bounds.max());
        let base = (self.bounds.height() * 0.3).min(self.bounds.width() * 0.3) / 2.0;
        let (cx, cy) = (self.bounds.center().x, self.bounds.center().y);
        Polygon::new(match self.stem_side() {
            StemSide::Top => vec![Vec2::new(cx - base, min.y), Vec2::new(cx + base, min.y), self.tip],
            StemSide::Bottom => vec![Vec2::new(cx - base, max.y), Vec2::new(cx + base, max.y), self.tip],
            StemSide::Left => vec![Vec2::new(min.x, cy - base), Vec2::new(min.x, cy + base), self.tip],
            StemSide::Right => vec![Vec2::new(max.x, cy - base), Vec2::new(max.x, cy + base), self.tip],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn callout(tip: Vec2<Pixels>) -> Callout<'static> {
        Callout::new(
            Rect::new(Vec2::<Pixels>::new(10.0, 10.0), Vec2::<Pixels>::new(100.0, 40.0)),
            tip,
            "Hint",
            ControlState::Normal,
            Color::<f64>::new(0.2, 0.5, 0.9),
        )
    }

    #[test]
    fn stem_side_follows_dominant_axis() {
        assert_eq!(callout(Vec2::<Pixels>::new(60.0, -30.0)).stem_side(), StemSide::Top);
        assert_eq!(callout(Vec2::<Pixels>::new(60.0, 90.0)).stem_side(), StemSide::Bottom);
        assert_eq!(callout(Vec2::<Pixels>::new(-50.0, 30.0)).stem_side(), StemSide::Left);
        assert_eq!(callout(Vec2::<Pixels>::new(200.0, 30.0)).stem_side(), StemSide::Right);
    }

    #[test]
    fn stem_side_tie_resolves_vertically() {
        // Equal |dx| = |dy| → vertical wins.
        assert_eq!(callout(Vec2::<Pixels>::new(110.0, 90.0)).stem_side(), StemSide::Bottom);
    }

    #[test]
    fn stem_polygon_apexes_at_tip() {
        let tip = Vec2::<Pixels>::new(60.0, -20.0);
        let polygon = callout(tip).stem_polygon();
        assert_eq!(polygon[2], tip);
        // Base sits on the top edge.
        assert_eq!(polygon[0].y, 10.0);
        assert_eq!(polygon[1].y, 10.0);
    }
}

//! The [`SectorButton`] spec — a labeled wedge in a radial menu,
//! bridging to `OrbitLayout`/`FillSector` territory.

use crate::ops::ControlState;
use ab_glyph::FontVec;
use smearor_commons_color::Color;
use smearor_commons_geometry::Annulus;
use smearor_commons_geometry::Arc;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Vec2;

/// A pie-menu wedge: `annulus` + `arc` geometry (as laid out by
/// `OrbitLayout`), `state`-driven colors from `accent`, label or icon
/// centered on the arc bisector.
#[derive(Debug, Clone, Copy)]
pub struct SectorButton<'a> {
    /// Radial extent of the wedge (inner hole to outer rim).
    pub annulus: Annulus<Pixels>,
    /// Angular span of the wedge.
    pub arc: Arc,
    /// Label text; may be empty for icon-only wedges.
    pub label: &'a str,
    /// Label font; `None` falls back to the backend's built-in font.
    pub font: Option<&'a FontVec>,
    /// Interaction state driving the derived colors.
    pub state: ControlState,
    /// The one mandatory color slot — fill/stroke/ink derive from it.
    pub accent: Color<f64>,
}

impl<'a> SectorButton<'a> {
    /// Creates a wedge button.
    pub fn new(annulus: Annulus<Pixels>, arc: Arc, label: &'a str, state: ControlState, accent: Color<f64>) -> Self {
        Self {
            annulus,
            arc,
            label,
            font: None,
            state,
            accent,
        }
    }

    /// Sets the label font.
    pub fn with_font(mut self, font: &'a FontVec) -> Self {
        self.font = Some(font);
        self
    }

    /// The label anchor — the point on the arc bisector at the
    /// annulus' mid radius.
    pub fn label_anchor(&self) -> Vec2<Pixels> {
        let direction = self.arc.start + self.arc.width * Fraction::HALF;
        let radius = self.annulus.mid_radius_f64();
        Vec2::<Pixels>::new(
            self.annulus.center.x + radius * direction.as_f64().cos(),
            self.annulus.center.y + radius * direction.as_f64().sin(),
        )
    }

    /// Whether `point` lies inside the wedge — radial extent and
    /// angular span must both contain it.
    pub fn hit(&self, point: Vec2<Pixels>) -> bool {
        if !self.annulus.contains(&point) {
            return false;
        }
        let direction = RotationRad::new((point.y - self.annulus.center.y).atan2(point.x - self.annulus.center.x));
        self.arc.contains(direction)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    fn button() -> SectorButton<'static> {
        SectorButton::new(
            Annulus::new(Vec2::<Pixels>::new(100.0, 100.0), 30.0, 80.0),
            Arc::new(RotationRad::new(0.0), RotationRad::new(FRAC_PI_2)),
            "Play",
            ControlState::Normal,
            Color::<f64>::new(0.2, 0.5, 0.9),
        )
    }

    #[test]
    fn label_anchor_sits_on_bisector_at_mid_radius() {
        let anchor = button().label_anchor();
        let distance = ((anchor.x - 100.0).powi(2) + (anchor.y - 100.0).powi(2)).sqrt();
        assert!((distance - 55.0).abs() < 1e-9);
        // Bisector at 45°: x and y offsets from the center are equal.
        assert!(((anchor.x - 100.0) - (anchor.y - 100.0)).abs() < 1e-9);
    }

    #[test]
    fn hit_needs_annulus_and_arc() {
        let button = button();
        // Mid radius, mid arc (45°, down-right diagonal in y-down space).
        assert!(button.hit(Vec2::<Pixels>::new(100.0 + 39.0, 100.0 + 39.0)));
        // Inside annulus but outside arc (90°+).
        assert!(!button.hit(Vec2::<Pixels>::new(100.0 - 39.0, 100.0 + 39.0)));
        // Inside inner hole.
        assert!(!button.hit(Vec2::<Pixels>::new(100.0, 100.0)));
        // Outside outer rim.
        assert!(!button.hit(Vec2::<Pixels>::new(190.0, 100.0)));
    }
}

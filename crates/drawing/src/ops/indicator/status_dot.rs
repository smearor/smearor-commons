use smearor_commons_color::Color;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Pixels;

/// A filled dot flagging status — online/error/pending semantics live
/// in the consumer's color choice; an optional outer ring gives the
/// "activity" pulse on top.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatusDot {
    /// The dot's disc.
    pub circle: Circle<Pixels>,
    /// Dot color.
    pub color: Color<f64>,
    /// Optional halo ring color — typically a faded copy of `color`.
    pub halo: Option<Color<f64>>,
}

impl StatusDot {
    pub fn new(circle: Circle<Pixels>, color: Color<f64>) -> Self {
        Self { circle, color, halo: None }
    }

    /// Sets `halo` — the outer ring drawn under the dot.
    pub fn with_halo(mut self, halo: Color<f64>) -> Self {
        self.halo = Some(halo);
        self
    }

    /// The halo disc — `1.6×` the dot radius, centered.
    pub fn halo_circle(&self) -> Circle<Pixels> {
        Circle::new(self.circle.center, self.circle.radius * 1.6)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use smearor_commons_geometry::Vec2;

    #[test]
    fn halo_circle_scales_around_center() {
        let dot = StatusDot::new(Circle::new(Vec2::<Pixels>::new(10.0, 20.0), 5.0), Color::<f64>::new(1.0, 0.0, 0.0));
        assert_eq!(dot.halo, None);
        let halo = dot.halo_circle();
        assert_eq!(halo.center, Vec2::<Pixels>::new(10.0, 20.0));
        assert!((halo.radius - 8.0).abs() < 1e-9);
    }
}

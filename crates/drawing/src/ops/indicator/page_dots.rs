//! The [`PageDots`] spec — a row of dots flagging the active page.

use smearor_commons_color::Color;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;

/// A paged-content indicator: `count` dots spaced evenly inside
/// `bounds`, the `index` dot lit. The dot row centers itself —
/// `dot_center`/`dot_radius` are the single geometry source for
/// rendering and `dot_at` hit-testing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageDots {
    /// Bounding box the dot row centers inside.
    pub bounds: Rect<Pixels>,
    /// Total dot count; `0` renders nothing.
    pub count: usize,
    /// The lit dot — clamped into range when out of bounds.
    pub index: usize,
    /// Lit dot color.
    pub color: Color<f64>,
    /// Unlit dot color.
    pub track: Color<f64>,
}

impl PageDots {
    /// Creates a dot row inside `bounds`.
    pub fn new(bounds: Rect<Pixels>, count: usize, index: usize, color: Color<f64>, track: Color<f64>) -> Self {
        Self {
            bounds,
            count,
            index,
            color,
            track,
        }
    }

    /// The effective lit index — `index` clamped into range, `None`
    /// for `count == 0`.
    pub fn index_clamped(&self) -> Option<usize> {
        if self.count == 0 { None } else { Some(self.index.min(self.count - 1)) }
    }

    /// Dot radius: a third of the row height, also bounded so the
    /// row fits horizontally.
    pub fn dot_radius(&self) -> f64 {
        let by_height = self.bounds.height() / 3.0;
        let by_width = if self.count == 0 {
            0.0
        } else {
            self.bounds.width() / (self.count as f64 * 3.0)
        };
        by_height.min(by_width).max(0.0)
    }

    /// Center of the `i`-th dot — the row centers inside `bounds`.
    pub fn dot_center(&self, i: usize) -> Vec2<Pixels> {
        let radius = self.dot_radius();
        let spacing = radius * 3.0;
        let row_width = spacing * (self.count.saturating_sub(1) as f64);
        let start = self.bounds.center().x - row_width / 2.0;
        Vec2::<Pixels>::new(start + spacing * i as f64, self.bounds.center().y)
    }

    /// The dot `index` containing `point` — a generous
    /// `1.5×`-radius touch target — if any.
    pub fn dot_at(&self, point: Vec2<Pixels>) -> Option<usize> {
        let radius = self.dot_radius();
        (0..self.count).find(|&i| Circle::new(self.dot_center(i), radius * 1.5).contains(&point))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dots() -> PageDots {
        PageDots::new(
            Rect::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(120.0, 12.0)),
            4,
            2,
            Color::<f64>::new(0.2, 0.5, 0.9),
            Color::<f64>::new(0.2, 0.2, 0.2),
        )
    }

    #[test]
    fn row_centers_in_bounds() {
        let dots = dots();
        let first = dots.dot_center(0);
        let last = dots.dot_center(3);
        assert!(((first.x + last.x) / 2.0 - 60.0).abs() < 1e-9);
        assert_eq!(first.y, 6.0);
    }

    #[test]
    fn dot_at_hits_the_right_dot() {
        let dots = dots();
        let center = dots.dot_center(1);
        assert_eq!(dots.dot_at(center), Some(1));
        assert_eq!(dots.dot_at(Vec2::<Pixels>::new(-50.0, -50.0)), None);
    }

    #[test]
    fn index_clamps_and_empty_row_is_nothing() {
        let clamped = PageDots { index: 99, ..dots() };
        assert_eq!(clamped.index_clamped(), Some(3));
        let empty = PageDots { count: 0, ..dots() };
        assert_eq!(empty.index_clamped(), None);
    }
}

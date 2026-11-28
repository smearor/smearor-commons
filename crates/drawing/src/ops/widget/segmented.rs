//! The [`SegmentedControl`] spec — a row of adjacent cells selecting
//! exactly one option.

use crate::ops::ControlState;
use crate::ops::Orientation;
use crate::ops::segments::segment_rects;
use ab_glyph::FontVec;
use smearor_commons_color::Color;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Vec2;

/// A one-of-N selector: `labels` partition `bounds` into equal cells
/// via the shared `segment_rects` split (same helper `Meter` and
/// `Stepper` use — segment splitting has exactly one implementation),
/// `selected` highlights one cell.
#[derive(Debug, Clone, Copy)]
pub struct SegmentedControl<'a> {
    /// Bounding box of the whole strip.
    pub bounds: Rect<Pixels>,
    /// Reading direction of the cell split.
    pub orientation: Orientation,
    /// One label per cell; an empty slice renders nothing.
    pub labels: &'a [&'a str],
    /// Label font; `None` falls back to the backend's built-in font.
    pub font: Option<&'a FontVec>,
    /// The highlighted cell index — clamped into range when out of
    /// bounds, an empty `labels` slice selects nothing.
    pub selected: usize,
    /// Interaction state driving the derived colors.
    pub state: ControlState,
    /// The one mandatory color slot — cell and ink colors derive
    /// from it.
    pub accent: Color<f64>,
    /// Pixel gap between cells.
    pub gap: Pixels<f32>,
}

impl<'a> SegmentedControl<'a> {
    /// Creates a segmented control over `bounds`.
    pub fn new(bounds: Rect<Pixels>, orientation: Orientation, labels: &'a [&'a str], selected: usize, state: ControlState, accent: Color<f64>) -> Self {
        Self {
            bounds,
            orientation,
            labels,
            font: None,
            selected,
            state,
            accent,
            gap: Pixels::new(1.0),
        }
    }

    /// Sets the label font.
    pub fn with_font(mut self, font: &'a FontVec) -> Self {
        self.font = Some(font);
        self
    }

    /// Sets the inter-cell gap.
    pub fn with_gap(mut self, gap: Pixels<f32>) -> Self {
        self.gap = gap;
        self
    }

    /// The cell rects — one per label, in order. Shared with
    /// `segment_at` so rendering and hit-testing agree.
    pub fn cells(&self) -> Vec<Rect<Pixels>> {
        segment_rects(self.bounds, self.orientation, self.labels.len(), self.gap)
    }

    /// The effective selected cell — `selected` clamped into range,
    /// `None` for empty `labels`.
    pub fn selected_index(&self) -> Option<usize> {
        if self.labels.is_empty() {
            None
        } else {
            Some(self.selected.min(self.labels.len() - 1))
        }
    }

    /// The cell index containing `point`, if any.
    pub fn segment_at(&self, point: Vec2<Pixels>) -> Option<usize> {
        self.cells().iter().position(|cell| cell.contains(&point))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn control() -> SegmentedControl<'static> {
        SegmentedControl::new(
            Rect::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(122.0, 30.0)),
            Orientation::Horizontal,
            &["Low", "Mid", "High"],
            1,
            ControlState::Normal,
            Color::<f64>::new(0.2, 0.5, 0.9),
        )
    }

    #[test]
    fn segment_at_matches_cells() {
        let control = control();
        assert_eq!(control.segment_at(Vec2::<Pixels>::new(20.0, 15.0)), Some(0));
        assert_eq!(control.segment_at(Vec2::<Pixels>::new(61.0, 15.0)), Some(1));
        assert_eq!(control.segment_at(Vec2::<Pixels>::new(110.0, 15.0)), Some(2));
        assert_eq!(control.segment_at(Vec2::<Pixels>::new(61.0, 40.0)), None);
    }

    #[test]
    fn selected_index_clamps() {
        let control = SegmentedControl { selected: 99, ..control() };
        assert_eq!(control.selected_index(), Some(2));
        let empty = SegmentedControl::new(control.bounds, control.orientation, &[], 0, control.state, control.accent);
        assert_eq!(empty.selected_index(), None);
        assert!(empty.cells().is_empty());
    }
}

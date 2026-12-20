//! Pointer routing — canvas-coordinate hit-testing against the pad
//! grid and the numpad's inner cell grid.

use gtk4::DrawingArea;
use smearor_commons_geometry::FitTransform;
use smearor_commons_geometry::Grid;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_geometry::Vec2;
use smearor_commons_geometry::WidgetSizeExt;

use crate::layout::CANVAS;
use crate::layout::KEYS;
use crate::layout::key_rect;
use crate::model::NUMPAD_KEY;

/// The canvas→widget fit for the current zoom — the same transform
/// `draw_func` renders through, so input and output never diverge.
pub fn view_fit(area: &DrawingArea, zoom: ScaleFactor) -> FitTransform {
    FitTransform::centered(CANVAS.map(f64::from), area.allocated_size().map(f64::from), zoom)
}

/// The key under `point`, if any — the input-side mirror of
/// `key_rect`.
pub fn key_at(point: Vec2<Pixels>) -> Option<usize> {
    (0..KEYS).find(|&i| key_rect(i).is_some_and(|r| r.contains(&point)))
}

/// The inner numpad cell under `point` — `Grid::index` over the
/// numpad key's own sub-grid, the hit-test counterpart of the
/// renderer's `Grid::cell`.
pub fn numpad_cell_at(point: Vec2<Pixels>) -> Option<u32> {
    let key = key_rect(NUMPAD_KEY)?;
    let local = Vec2::<Pixels>::new(point.x - key.min.x, point.y - key.min.y);
    let inner = Grid::new(3, 3);
    (0..inner.capacity())
        .filter_map(|i| inner.cell(i))
        .find(|cell| inner.rect_within(*cell, Rect::new(Vec2::<Pixels>::default(), key.size)).contains(&local))
        .and_then(|cell| inner.index(cell))
}

//! Pointer routing — canvas-coordinate hit-testing against the pad
//! grid and the span group's member keys.

use gtk4::DrawingArea;
use smearor_commons_geometry::FitTransform;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_geometry::Vec2;
use smearor_commons_geometry::WidgetSizeExt;

use crate::layout::CANVAS;
use crate::layout::KEYS;
use crate::layout::SPAN_KEYS;
use crate::layout::key_rect;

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

/// The span member under `point` — the input-side mirror of the head
/// member's combined render: a pad hit resolves to the member's
/// `span_index`, which `SpanGrid::cells_of_key` maps onto cells.
pub fn span_index_at(point: Vec2<Pixels>) -> Option<u32> {
    let key = key_at(point)?;
    SPAN_KEYS.iter().position(|&i| i == key).map(|i| i as u32)
}

//! Pointer routing — canvas-coordinate mapping and hit-testing
//! against the spec helpers.

use gtk4::DrawingArea;
use smearor_commons_geometry::FitTransform;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_geometry::Vec2;
use smearor_commons_geometry::WidgetSizeExt;

use crate::model::CANVAS;
use crate::model::Demo;
use crate::model::Hit;
use crate::scene::Specs;

/// The canvas→widget fit for the current zoom — the same transform
/// `draw_func` renders through, so input and output never diverge.
pub fn view_fit(area: &DrawingArea, zoom: ScaleFactor) -> FitTransform {
    FitTransform::centered(CANVAS.map(f64::from), area.allocated_size().map(f64::from), zoom)
}

/// Pointer position `at` in widget coordinates → canvas coordinates.
pub fn canvas_point(area: &DrawingArea, zoom: ScaleFactor, at: Vec2<Pixels>) -> Vec2<Pixels> {
    view_fit(area, zoom).to_child(at)
}

/// Maps a canvas point onto the widget it hits — the same `hit`
/// helpers consumers use for pointer routing.
pub fn hit_at(specs: &Specs<'_>, point: Vec2<Pixels>) -> Option<Hit> {
    if specs.slider.hit(point) {
        return Some(Hit::Slider);
    }
    if specs.dial.hit(point) {
        return Some(Hit::Dial);
    }
    if specs.fader.hit(point) {
        return Some(Hit::Fader);
    }
    if specs.drawbar.hit(point) {
        return Some(Hit::Drawbar);
    }
    if specs.wheel.hit(point) {
        return Some(Hit::Wheel);
    }
    if specs.button.hit(point) {
        return Some(Hit::Apply);
    }
    if specs.icon_button.hit(point) {
        return Some(Hit::Play);
    }
    if specs.toggle.bounds.contains(&point) {
        return Some(Hit::Toggle);
    }
    if specs.checkbox.hit(point) {
        return Some(Hit::Check);
    }
    if specs.stepper.minus_hit(point) {
        return Some(Hit::Minus);
    }
    if specs.stepper.plus_hit(point) {
        return Some(Hit::Plus);
    }
    None
}

/// Applies the drag to the pressed widget — the hit spec's own
/// geometry (`fraction_at`/`value_at`) maps the point back to a
/// value, so rendering and input agree by construction.
pub fn apply_drag(demo: &mut Demo, specs: &Specs<'_>, point: Vec2<Pixels>) {
    match demo.pressed {
        Some(Hit::Slider) => demo.slider = specs.slider.fraction_at(point).clamped(),
        Some(Hit::Dial) => demo.dial = specs.dial.value_at(point).clamped(),
        Some(Hit::Fader) => demo.fader = specs.fader.fraction_at(point).clamped(),
        Some(Hit::Drawbar) => {
            let snapped = (specs.drawbar.fraction_at(point).as_f64() * 8.0).round() / 8.0;
            demo.drawbar = Fraction::new(snapped).clamped();
        }
        Some(Hit::Wheel) => demo.wheel = specs.wheel.value_at(point).clamped(),
        _ => {}
    }
}

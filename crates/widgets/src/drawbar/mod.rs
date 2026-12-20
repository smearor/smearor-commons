//! An organ drawbar: like a fader but inverted (pull down = more)
//! and notched - it snaps to `0..=8` steps like a Hammond.

mod state;

use crate::draw::LABEL_HEIGHT;
use crate::draw::font;
use crate::draw::text_centered_x;
use crate::draw::text_left;
use crate::drawbar::state::DrawbarState;
use crate::palette;
use cairo::FontWeight;
use glib::Propagation;
use gtk4::DrawingArea;
use gtk4::EventControllerScroll;
use gtk4::EventControllerScrollFlags;
use gtk4::EventSequenceState;
use gtk4::GestureDrag;
use gtk4::prelude::*;
use smearor_commons_color::Color;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::ControlState;
use smearor_commons_drawing::DrawControlOps;
use smearor_commons_drawing::Orientation;
use smearor_commons_drawing::Slider;
use smearor_commons_drawing::ThumbShape;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Size;
use smearor_commons_geometry::Vec2;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

/// The number of drawbar steps minus one (`0..=8`).
const STEPS: f64 = 8.0;
/// The drawbar's minimum size.
const MIN_SIZE: Size<i32> = Size::new(44, 160);

/// An inverted notched slider for organ registrations. The value
/// runs `0..=8`, snapping to integer steps.
#[derive(Clone)]
pub struct Drawbar {
    /// The widget to pack into layouts.
    pub widget: DrawingArea,
    /// The shared state.
    state: Rc<DrawbarState>,
}

impl Drawbar {
    /// Creates a drawbar with a label and an accent color.
    pub fn new(label: &str, accent: Color<f64>) -> Self {
        let widget = DrawingArea::builder()
            .width_request(MIN_SIZE.x)
            .height_request(MIN_SIZE.y)
            .vexpand(true)
            .build();
        let drawbar = Self {
            widget,
            state: Rc::new(DrawbarState {
                value: Cell::new(0.0),
                accent,
                label: label.to_string(),
                callback: RefCell::new(None),
            }),
        };
        drawbar.setup_draw();
        drawbar.setup_gestures();
        drawbar
    }

    /// The current step `0..=8`.
    pub fn value(&self) -> f64 {
        self.state.value.get()
    }

    /// Sets the step without invoking the callback.
    pub fn set_value(&self, value: f64) {
        self.state.value.set(value.clamp(0.0, STEPS).round());
        self.widget.queue_draw();
    }

    /// Connects the change callback - replaces the previous one.
    pub fn connect_change(&self, callback: impl Fn(f64) + 'static) {
        *self.state.callback.borrow_mut() = Some(Box::new(callback));
    }

    /// Sets the value and notifies the callback.
    fn apply_value(&self, value: f64) {
        let value = value.clamp(0.0, STEPS).round();
        if (value - self.state.value.get()).abs() < f64::EPSILON {
            return;
        }
        self.state.value.set(value);
        self.widget.queue_draw();
        if let Some(callback) = self.state.callback.borrow().as_ref() {
            callback(value);
        }
    }

    /// Maps a y coordinate to the step value `0..=8` - the spec's
    /// non-inverted fraction (top = `0`, pulling down increases).
    fn value_at(&self, y: f64) -> f64 {
        let size = Size::new(self.widget.width() as f64, self.widget.height() as f64);
        slider_spec(&self.state, size).fraction_at(Vec2::new(0.0, y)).as_f64() * STEPS
    }

    /// Wires the draw callback.
    fn setup_draw(&self) {
        let state = self.state.clone();
        self.widget.set_draw_func(move |_, ctx, width, height| {
            let mut target = CairoTarget::new(ctx, Size::new(width, height));
            draw(&state, &mut target);
        });
    }

    /// Wires drag and scroll gestures.
    fn setup_gestures(&self) {
        let drag = GestureDrag::new();
        {
            let drawbar = self.clone();
            drag.connect_drag_begin(move |gesture, _, y| {
                drawbar.apply_value(drawbar.value_at(y));
                gesture.set_state(EventSequenceState::Claimed);
            });
        }
        {
            let drawbar = self.clone();
            drag.connect_drag_update(move |gesture, _, dy| {
                if let Some((_, start_y)) = gesture.start_point() {
                    drawbar.apply_value(drawbar.value_at(start_y + dy));
                }
            });
        }
        self.widget.add_controller(drag);

        let scroll = EventControllerScroll::new(EventControllerScrollFlags::VERTICAL);
        {
            let drawbar = self.clone();
            scroll.connect_scroll(move |_, _, dy| {
                drawbar.apply_value(drawbar.state.value.get() + dy.signum());
                Propagation::Stop
            });
        }
        self.widget.add_controller(scroll);
    }
}

/// Renders the drawbar: slotted track with notches and a thumb.
/// The `Slider` spec covering the track area above the label
/// strip - nine notches for the `0..=8` steps, top-down like a
/// real drawbar (pull down = more).
fn slider_spec(state: &DrawbarState, size: Size<f64>) -> Slider {
    let bounds = Rect::from_size(Size::new(size.x, (size.y - LABEL_HEIGHT.as_f64()).max(0.0)).with_unit());
    Slider::new(
        bounds,
        Orientation::Vertical,
        Fraction::new(state.value.get() / STEPS),
        ControlState::Normal,
        state.accent,
        palette::TRACK,
    )
    .with_thumb(ThumbShape::Grip)
    .with_notches(9)
}

fn draw(state: &DrawbarState, target: &mut CairoTarget) {
    let ctx = target.context().clone();
    let size: Size<f64> = target.size().into();
    let cx = size.half().x;
    let slider = slider_spec(state, size);
    let notches = slider.notch_centers();
    let _ = target.draw_slider(slider);

    // Step numbers at the notch rows.
    font(&ctx, 8.0, FontWeight::Normal);
    palette::LABEL.apply(&ctx);
    for (step, center) in notches.iter().enumerate() {
        text_left(&ctx, &step.to_string(), cx + 7.0, center.y);
    }

    // Label.
    palette::LABEL.apply(&ctx);
    font(&ctx, 11.0, FontWeight::Normal);
    text_centered_x(&ctx, &state.label, cx, size.y - 3.0);
}

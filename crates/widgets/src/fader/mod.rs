//! A vertical fader: absolute touch positioning, a track and a
//! thumb with a grip line.

mod state;

use crate::draw::LABEL_HEIGHT;
use crate::draw::font;
use crate::draw::text_centered_x;
use crate::fader::state::FaderState;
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

/// The scroll step in normalized units.
const SCROLL_STEP: f64 = 0.05;
/// The fader's minimum size.
const MIN_SIZE: Size<i32> = Size::new(56, 180);

/// A vertical fader for mixer-style parameters. Touching the track
/// moves the thumb straight to the finger.
#[derive(Clone)]
pub struct Fader {
    /// The widget to pack into layouts.
    pub widget: DrawingArea,
    /// The shared state.
    state: Rc<FaderState>,
}

impl Fader {
    /// Creates a fader with a label and an accent color.
    pub fn new(label: &str, accent: Color<f64>) -> Self {
        let widget = DrawingArea::builder()
            .width_request(MIN_SIZE.x)
            .height_request(MIN_SIZE.y)
            .vexpand(true)
            .build();
        let fader = Self {
            widget,
            state: Rc::new(FaderState {
                value: Cell::new(0.75),
                accent,
                label: label.to_string(),
                callback: RefCell::new(None),
            }),
        };
        fader.setup_draw();
        fader.setup_gestures();
        fader
    }

    /// The current normalized value.
    pub fn value(&self) -> f64 {
        self.state.value.get()
    }

    /// Sets the value without invoking the callback.
    pub fn set_value(&self, value: f64) {
        self.state.value.set(value.clamp(0.0, 1.0));
        self.widget.queue_draw();
    }

    /// Connects the change callback - replaces the previous one.
    pub fn connect_change(&self, callback: impl Fn(f64) + 'static) {
        *self.state.callback.borrow_mut() = Some(Box::new(callback));
    }

    /// Sets the value and notifies the callback.
    fn apply_value(&self, value: f64) {
        let value = value.clamp(0.0, 1.0);
        if (value - self.state.value.get()).abs() < f64::EPSILON {
            return;
        }
        self.state.value.set(value);
        self.widget.queue_draw();
        if let Some(callback) = self.state.callback.borrow().as_ref() {
            callback(value);
        }
    }

    /// Maps a y coordinate to the normalized value - inverted
    /// through the same `Slider` spec the draw pass uses.
    fn value_at(&self, y: f64) -> f64 {
        let size = Size::new(self.widget.width() as f64, self.widget.height() as f64);
        slider_spec(&self.state, size).fraction_at(Vec2::new(0.0, y)).as_f64()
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
            let fader = self.clone();
            drag.connect_drag_begin(move |gesture, _, y| {
                fader.apply_value(fader.value_at(y));
                gesture.set_state(EventSequenceState::Claimed);
            });
        }
        {
            let fader = self.clone();
            drag.connect_drag_update(move |gesture, _, dy| {
                if let Some((_, start_y)) = gesture.start_point() {
                    fader.apply_value(fader.value_at(start_y + dy));
                }
            });
        }
        self.widget.add_controller(drag);

        let scroll = EventControllerScroll::new(EventControllerScrollFlags::VERTICAL);
        {
            let fader = self.clone();
            scroll.connect_scroll(move |_, _, dy| {
                fader.apply_value(fader.state.value.get() - dy * SCROLL_STEP);
                Propagation::Stop
            });
        }
        self.widget.add_controller(scroll);
    }
}

/// Renders the fader: track, accent fill, thumb, label.
/// The `Slider` spec covering the track area above the label
/// strip - single geometry source for draw and hit mapping.
fn slider_spec(state: &FaderState, size: Size<f64>) -> Slider {
    let bounds = Rect::from_size(Size::new(size.x, (size.y - LABEL_HEIGHT.as_f64()).max(0.0)).with_unit());
    Slider::new(
        bounds,
        Orientation::Vertical,
        Fraction::new(state.value.get()),
        ControlState::Normal,
        state.accent,
        palette::TRACK,
    )
    .with_thumb(ThumbShape::Grip)
    .with_inverted(true)
}

fn draw(state: &FaderState, target: &mut CairoTarget) {
    let size: Size<f64> = target.size().into();
    let cx = size.half().x;
    let _ = target.draw_slider(slider_spec(state, size));

    // Label.
    let ctx = target.context().clone();
    palette::LABEL.apply(&ctx);
    font(&ctx, 11.0, FontWeight::Normal);
    text_centered_x(&ctx, &state.label, cx, size.y - 3.0);
}

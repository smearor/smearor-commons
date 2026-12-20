//! The shared wheel core used by [`PitchWheel`] and [`ModWheel`]:
//! a striped vertical wheel with absolute touch positioning.
//!
//! Wheels either stay where the finger leaves them (modulation)
//! or spring back to their rest position (pitch bend).

mod state;

use crate::palette;
use crate::wheel::state::WheelState;
use glib::ControlFlow;
use gtk4::DrawingArea;
use gtk4::EventControllerScroll;
use gtk4::EventControllerScrollFlags;
use gtk4::EventSequenceState;
use gtk4::GestureDrag;
use gtk4::glib;
use gtk4::prelude::*;
use smearor_commons_color::Color;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::ControlState;
use smearor_commons_drawing::DrawControlOps;
use smearor_commons_drawing::Wheel as WheelSpec;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Size;
use smearor_commons_geometry::Vec2;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

/// The scroll step in normalized units.
const SCROLL_STEP: f64 = 0.04;
/// The spring animation's blend weight per tick (~60fps).
const SPRING_LERP: Fraction = Fraction::new(0.22);
/// The rest position for spring-loaded wheels.
const REST: f64 = 0.5;
/// The wheel body's margin to the widget's left and right edges.
const SIDE_MARGIN: Pixels = Pixels::new(8.0);
/// The wheel body's margin to the widget's top and bottom edges.
const END_MARGIN: Pixels = Pixels::new(14.0);
/// The wheel's minimum size - a narrow strip like a physical mod
/// wheel (roughly finger-width as a touch target); `vexpand` lets
/// it grow with the layout.
const MIN_SIZE: Size<i32> = Size::new(52, 200);

/// A vertical wheel control - the shared mechanics behind
/// [`PitchWheel`](crate::PitchWheel) and [`ModWheel`](crate::ModWheel). Values are normalized
/// `0.0..=1.0`; wrappers map them onto their domain.
#[derive(Clone)]
pub struct WheelCore {
    /// The widget to pack into layouts.
    pub widget: DrawingArea,
    /// The shared state.
    state: Rc<WheelState>,
}

impl WheelCore {
    /// Creates a wheel. `spring` makes it return to the rest
    /// position on release; `detent` draws a center mark.
    pub fn new(spring: bool, detent: bool, accent: Color<f64>) -> Self {
        let widget = DrawingArea::builder()
            .width_request(MIN_SIZE.x)
            .height_request(MIN_SIZE.y)
            .vexpand(true)
            .build();
        let wheel = Self {
            widget,
            state: Rc::new(WheelState {
                value: Cell::new(if spring { REST } else { 0.0 }),
                spring,
                detent,
                accent,
                springing: Cell::new(false),
                callback: RefCell::new(None),
            }),
        };
        wheel.setup_draw();
        wheel.setup_gestures();
        wheel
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

    /// Maps a y coordinate to the normalized value (top = `1.0`)
    /// through the same `Wheel` spec the draw pass uses.
    fn value_at(&self, y: f64) -> f64 {
        let size = Size::new(self.widget.width() as f64, self.widget.height() as f64);
        wheel_spec(&self.state, size).value_at(Vec2::new(0.0, y)).as_f64()
    }

    /// Starts the spring-back animation toward [`REST`].
    fn spring_back(&self) {
        if self.state.springing.replace(true) {
            return;
        }
        let wheel = self.clone();
        self.widget.add_tick_callback(move |_, _| {
            let current = wheel.state.value.get();
            let next = current + (REST - current) * SPRING_LERP;
            if (next - REST).abs() < 0.005 {
                wheel.apply_value(REST);
                wheel.state.springing.set(false);
                return ControlFlow::Break;
            }
            wheel.apply_value(next);
            ControlFlow::Continue
        });
    }

    /// Wires the draw callback.
    fn setup_draw(&self) {
        let state = self.state.clone();
        self.widget.set_draw_func(move |_, ctx, width, height| {
            let mut target = CairoTarget::new(ctx, Size::new(width, height));
            draw(&state, &mut target);
        });
    }

    /// Wires drag, release and scroll gestures.
    fn setup_gestures(&self) {
        let drag = GestureDrag::new();
        {
            let wheel = self.clone();
            drag.connect_drag_begin(move |gesture, _, y| {
                wheel.state.springing.set(false);
                wheel.apply_value(wheel.value_at(y));
                gesture.set_state(EventSequenceState::Claimed);
            });
        }
        {
            let wheel = self.clone();
            drag.connect_drag_update(move |gesture, _, dy| {
                if let Some((_, start_y)) = gesture.start_point() {
                    wheel.apply_value(wheel.value_at(start_y + dy));
                }
            });
        }
        {
            let wheel = self.clone();
            drag.connect_drag_end(move |_, _, _| {
                if wheel.state.spring {
                    wheel.spring_back();
                }
            });
        }
        self.widget.add_controller(drag);

        let scroll = EventControllerScroll::new(EventControllerScrollFlags::VERTICAL);
        {
            let wheel = self.clone();
            scroll.connect_scroll(move |_, _, dy| {
                wheel.apply_value(wheel.state.value.get() - dy * SCROLL_STEP);
                glib::Propagation::Stop
            });
        }
        self.widget.add_controller(scroll);
    }
}

/// The wheel body within the widget - the track the value travels.
fn wheel_rect(size: Size<f64>) -> Rect<Pixels> {
    Rect::from_size(size.with_unit()).inset_xy(SIDE_MARGIN, END_MARGIN)
}

/// The `Wheel` spec over the body rect - single geometry source
/// for stripes, band, detent and the y-to-value mapping.
fn wheel_spec(state: &WheelState, size: Size<f64>) -> WheelSpec {
    WheelSpec::new(wheel_rect(size), Fraction::new(state.value.get()), ControlState::Normal, state.accent, palette::TRACK).with_detent(state.detent)
}

/// Renders the wheel via the `Wheel` spec: body, knurled grip
/// stripes, accent band, center detent.
fn draw(state: &WheelState, target: &mut CairoTarget) {
    let _ = target.draw_wheel(wheel_spec(state, target.size().into()));
}

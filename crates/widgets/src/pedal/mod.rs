//! A pedal pad: a wide touch target that is held down (momentary)
//! or toggled (latching), for sustain/soft/expression.

mod state;

use crate::pedal::state::PedalState;
use gtk4::DrawingArea;
use gtk4::EventSequenceState;
use gtk4::GestureClick;
use gtk4::prelude::*;
use smearor_commons_color::Color;
use smearor_commons_drawing::Button;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::ControlState;
use smearor_commons_drawing::DrawControlOps;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Size;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

/// The pedal's minimum size.
const MIN_SIZE: Size<i32> = Size::new(96, 64);

/// A pedal pad for sustain, sostenuto or soft pedal semantics.
/// Momentary by default - `latching` makes taps toggle.
#[derive(Clone)]
pub struct Pedal {
    /// The widget to pack into layouts.
    pub widget: DrawingArea,
    /// The shared state.
    state: Rc<PedalState>,
}

impl Pedal {
    /// Creates a pedal with a label and an accent color.
    /// `latching` toggles on tap; `false` is momentary.
    pub fn new(label: &str, latching: bool, accent: Color<f64>) -> Self {
        let widget = DrawingArea::builder().width_request(MIN_SIZE.x).height_request(MIN_SIZE.y).build();
        let pedal = Self {
            widget,
            state: Rc::new(PedalState {
                down: Cell::new(false),
                latching,
                accent,
                label: label.to_string(),
                callback: RefCell::new(None),
            }),
        };
        pedal.setup_draw();
        pedal.setup_gestures();
        pedal
    }

    /// Whether the pedal is engaged.
    pub fn is_down(&self) -> bool {
        self.state.down.get()
    }

    /// Sets the pedal state without invoking the callback.
    pub fn set_down(&self, down: bool) {
        self.state.down.set(down);
        self.widget.queue_draw();
    }

    /// Connects the change callback - replaces the previous one.
    pub fn connect_change(&self, callback: impl Fn(bool) + 'static) {
        *self.state.callback.borrow_mut() = Some(Box::new(callback));
    }

    /// Sets the state and notifies the callback.
    fn apply_down(&self, down: bool) {
        if down == self.state.down.get() {
            return;
        }
        self.state.down.set(down);
        self.widget.queue_draw();
        if let Some(callback) = self.state.callback.borrow().as_ref() {
            callback(down);
        }
    }

    /// Wires the draw callback.
    fn setup_draw(&self) {
        let state = self.state.clone();
        self.widget.set_draw_func(move |_, ctx, width, height| {
            let mut target = CairoTarget::new(ctx, Size::new(width, height));
            draw(&state, &mut target);
        });
    }

    /// Wires press/release gestures.
    fn setup_gestures(&self) {
        let click = GestureClick::new();
        {
            let pedal = self.clone();
            click.connect_pressed(move |gesture, _, _, _| {
                gesture.set_state(EventSequenceState::Claimed);
                if pedal.state.latching {
                    pedal.apply_down(!pedal.state.down.get());
                } else {
                    pedal.apply_down(true);
                }
            });
        }
        {
            let pedal = self.clone();
            click.connect_released(move |_, _, _, _| {
                if !pedal.state.latching {
                    pedal.apply_down(false);
                }
            });
        }
        self.widget.add_controller(click);
    }
}

/// Renders the pedal pad via the `Button` spec: a rounded plate
/// whose derived colors come from the engaged state.
fn draw(state: &PedalState, target: &mut CairoTarget) {
    let size: Size<f64> = target.size().into();
    let pad = Rect::from_size(size.with_unit()).inset_xy(Pixels::new(2.0), Pixels::new(2.0));
    let engaged = if state.down.get() { ControlState::Pressed } else { ControlState::Normal };
    let button = Button::new(pad, &state.label, engaged, state.accent).with_corner_radius(Pixels::new(10.0f32));
    let _ = target.draw_button(button);
}

//! A rotary knob: a 270° arc turned by vertical drags, scroll
//! wheels or a tap on the arc ends.

mod state;

use crate::draw::font;
use crate::draw::text_centered_x;
use crate::knob::state::KnobState;
use crate::palette;
use cairo::FontWeight;
use glib::Propagation;
use gtk4::DrawingArea;
use gtk4::EventControllerScroll;
use gtk4::EventControllerScrollFlags;
use gtk4::GestureDrag;
use gtk4::prelude::*;
use smearor_commons_color::Color;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::ControlState;
use smearor_commons_drawing::Dial;
use smearor_commons_drawing::DrawControlOps;
use smearor_commons_geometry::Arc;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Size;
use std::cell::Cell;
use std::cell::RefCell;
use std::f64::consts::PI;
use std::rc::Rc;

/// The drag distance that sweeps the full range.
const DRAG_SPAN: Pixels = Pixels::new(160.0);
/// The scroll step in normalized units.
const SCROLL_STEP: f64 = 0.06;
/// The arc the value sweeps - 135° (lower-left) through 270°.
const ARC: Arc = Arc::new(RotationRad::new(0.75 * PI), RotationRad::new(1.5 * PI));
/// The knob's minimum size.
const MIN_SIZE: Size<i32> = Size::new(76, 92);

/// A rotary control for continuous parameters (volume, cutoff,
/// sends). The value is normalized `0.0..=1.0` - the caller maps
/// it onto its domain.
#[derive(Clone)]
pub struct Knob {
    /// The widget to pack into layouts.
    pub widget: DrawingArea,
    /// The shared state.
    state: Rc<KnobState>,
}

impl Knob {
    /// Creates a knob with a label and an accent color.
    pub fn new(label: &str, accent: Color<f64>) -> Self {
        let widget = DrawingArea::builder().width_request(MIN_SIZE.x).height_request(MIN_SIZE.y).build();
        let knob = Self {
            widget,
            state: Rc::new(KnobState {
                value: Cell::new(0.5),
                accent,
                label: label.to_string(),
                drag_start: Cell::new(0.5),
                callback: RefCell::new(None),
            }),
        };
        knob.setup_draw();
        knob.setup_gestures();
        knob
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
            let knob = self.clone();
            drag.connect_drag_begin(move |_, _, _| {
                knob.state.drag_start.set(knob.state.value.get());
            });
        }
        {
            let knob = self.clone();
            drag.connect_drag_update(move |_, _, dy| {
                knob.apply_value(knob.state.drag_start.get() - dy / DRAG_SPAN.as_f64());
            });
        }
        self.widget.add_controller(drag);

        let scroll = EventControllerScroll::new(EventControllerScrollFlags::VERTICAL);
        {
            let knob = self.clone();
            scroll.connect_scroll(move |_, _, dy| {
                knob.apply_value(knob.state.value.get() - dy * SCROLL_STEP);
                Propagation::Stop
            });
        }
        self.widget.add_controller(scroll);
    }
}

/// Renders the knob via the `Dial` spec: track arc, accent value
/// arc, pointer tick. The label stays widget-level chrome.
fn draw(state: &KnobState, target: &mut CairoTarget) {
    let size: Size<f64> = target.size().into();
    // The arc lives above the 18px label strip.
    let arc_area = Size::new(size.x, size.y - 18.0);
    let radius = arc_area.x.min(arc_area.y) / 2.0 - 6.0;
    if radius <= 0.0 {
        return;
    }
    let center = arc_area.half().with_unit();
    let circle = Circle::<Pixels>::new(center, radius);
    let dial = Dial::new(
        circle,
        ARC,
        Fraction::new(state.value.get()),
        ControlState::Normal,
        state.accent,
        palette::TRACK,
        Pixels::new(6.0f32),
    );
    let _ = target.draw_dial(dial);

    // Label.
    let ctx = target.context().clone();
    palette::LABEL.apply(&ctx);
    font(&ctx, 11.0, FontWeight::Normal);
    text_centered_x(&ctx, &state.label, center.x, size.y - 4.0);
}

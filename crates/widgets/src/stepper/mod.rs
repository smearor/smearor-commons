//! A number stepper: segmented -/+ zones around a value readout.
//!
//! The touch-table answer to `GtkSpinButton` - which is
//! horizontal-only and pointer-first. Horizontal layout reads
//! `[-] [value] [+]`, vertical reads `[+] [value] [-]` top to
//! bottom. A tap steps once, holding a segment repeats after a
//! short delay, and scrolling steps as well.

mod state;

use crate::draw::font;
use crate::draw::line;
use crate::draw::text_centered;
use crate::draw::with_rounded_clip;
use crate::palette;
use crate::stepper::state::StepperState;
use cairo::FontWeight;
use gtk4::DrawingArea;
use gtk4::EventControllerScroll;
use gtk4::EventControllerScrollFlags;
use gtk4::EventSequenceState;
use gtk4::GestureClick;
use gtk4::Orientation;
use gtk4::prelude::*;
use smearor_commons_color::Alpha;
use smearor_commons_color::Color;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::DrawPrimitiveOps;
use smearor_commons_drawing::FillRect;
use smearor_commons_drawing::StrokePolyline;
use smearor_commons_drawing::StrokeRect;
use smearor_commons_geometry::Interval;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Size;
use smearor_commons_geometry::Vec2;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

/// The hold delay before a pressed segment starts repeating.
const HOLD_DELAY: Duration = Duration::from_millis(450);
/// The repeat interval while a segment stays pressed.
const REPEAT: Duration = Duration::from_millis(130);
/// The corner radius of the control's outline.
const CORNER: Pixels = Pixels::new(8.0);
/// The stepper's minimum size when laid out vertically.
const VERTICAL_SIZE: Size<i32> = Size::new(48, 132);
/// The stepper's minimum size when laid out horizontally.
const HORIZONTAL_SIZE: Size<i32> = Size::new(156, 42);

/// An integer spinner for discrete parameters (octave, transpose,
/// program banks). Segments step on press - repeat kicks in while
/// held - and the glyphs dim at the range bounds.
#[derive(Clone)]
pub struct Stepper {
    /// The widget to pack into layouts.
    pub widget: DrawingArea,
    /// The shared state.
    state: Rc<StepperState>,
}

impl Stepper {
    /// Creates a stepper covering `range` in unit steps.
    pub fn new(orientation: Orientation, range: impl Into<Interval<i32>>, accent: Color<f64>) -> Self {
        let range = range.into();
        let size = match orientation {
            Orientation::Vertical => VERTICAL_SIZE,
            _ => HORIZONTAL_SIZE,
        };
        let widget = DrawingArea::builder().width_request(size.x).height_request(size.y).build();
        let stepper = Self {
            widget,
            state: Rc::new(StepperState {
                value: Cell::new(range.min),
                range,
                orientation,
                accent,
                pressed: Cell::new(0),
                hold_source: Cell::new(None),
                format: RefCell::new(Box::new(|value| format!("{value}"))),
                callback: RefCell::new(None),
            }),
        };
        stepper.setup_draw();
        stepper.setup_gestures();
        stepper
    }

    /// The current value.
    pub fn value(&self) -> i32 {
        self.state.value.get()
    }

    /// Sets the value without invoking the callback.
    pub fn set_value(&self, value: i32) {
        self.state.value.set(self.state.range.clamp(value));
        self.widget.queue_draw();
    }

    /// Sets the value display format - replaces the previous one.
    pub fn set_format(&self, format: impl Fn(i32) -> String + 'static) {
        *self.state.format.borrow_mut() = Box::new(format);
        self.widget.queue_draw();
    }

    /// Connects the change callback - replaces the previous one.
    pub fn connect_change(&self, callback: impl Fn(i32) + 'static) {
        *self.state.callback.borrow_mut() = Some(Box::new(callback));
    }

    /// Applies a `delta` step, clamped, and notifies the callback.
    fn step(&self, delta: i32) {
        let next = self.state.range.clamp(self.state.value.get() + delta);
        if next == self.state.value.get() {
            return;
        }
        self.state.value.set(next);
        self.widget.queue_draw();
        if let Some(callback) = self.state.callback.borrow().as_ref() {
            callback(next);
        }
    }

    /// Which segment a point lands on: `-1` for decrement,
    /// `+1` for increment, `0` for the value display.
    fn segment_at(&self, position: Vec2<Pixels>) -> i32 {
        let main = match self.state.orientation {
            Orientation::Vertical => position.y / (self.widget.height() as f64 / 3.0).max(1.0),
            _ => position.x / (self.widget.width() as f64 / 3.0).max(1.0),
        };
        match main as i32 {
            0 => match self.state.orientation {
                // Up increases, left decreases.
                Orientation::Vertical => 1,
                _ => -1,
            },
            2 => match self.state.orientation {
                Orientation::Vertical => -1,
                _ => 1,
            },
            _ => 0,
        }
    }

    /// Starts the hold-repeat: an initial delay, then repeats
    /// until `release` clears the source.
    fn start_repeat(&self, delta: i32) {
        let stepper = self.clone();
        let source = glib::timeout_add_local_once(HOLD_DELAY, move || {
            stepper.step(delta);
            let stepper_again = stepper.clone();
            let repeat = glib::timeout_add_local(REPEAT, move || {
                stepper_again.step(delta);
                glib::ControlFlow::Continue
            });
            stepper.state.hold_source.set(Some(repeat));
        });
        self.state.hold_source.set(Some(source));
    }

    /// Clears the pressed segment and cancels the hold-repeat.
    fn release(&self) {
        self.state.pressed.set(0);
        if let Some(source) = self.state.hold_source.take() {
            source.remove();
        }
        self.widget.queue_draw();
    }

    /// Wires the draw callback.
    fn setup_draw(&self) {
        let state = self.state.clone();
        self.widget.set_draw_func(move |_, ctx, width, height| {
            let mut target = CairoTarget::new(ctx, Size::new(width, height));
            draw(&state, &mut target);
        });
    }

    /// Wires press/hold and scroll gestures.
    fn setup_gestures(&self) {
        let click = GestureClick::new();
        {
            let stepper = self.clone();
            click.connect_pressed(move |gesture, _, x, y| {
                let segment = stepper.segment_at(Vec2::new(x, y));
                if segment == 0 {
                    return;
                }
                stepper.release();
                stepper.state.pressed.set(segment);
                stepper.step(segment);
                stepper.start_repeat(segment);
                gesture.set_state(EventSequenceState::Claimed);
            });
        }
        {
            let stepper = self.clone();
            click.connect_released(move |_, _, _, _| stepper.release());
        }
        {
            let stepper = self.clone();
            click.connect_stopped(move |_| stepper.release());
        }
        self.widget.add_controller(click);

        let scroll = EventControllerScroll::new(EventControllerScrollFlags::BOTH_AXES);
        {
            let stepper = self.clone();
            scroll.connect_scroll(move |_, dx, dy| {
                let delta = match stepper.state.orientation {
                    // Scrolling up or right increases.
                    Orientation::Vertical => -dy,
                    _ => dx,
                };
                if delta.abs() > 0.1 {
                    stepper.step(if delta > 0.0 { 1 } else { -1 });
                }
                glib::Propagation::Stop
            });
        }
        self.widget.add_controller(scroll);
    }
}

/// Renders the stepper: outlined pill, two glyph segments flanking
/// the centered value, accent highlight on the pressed segment.
fn draw(state: &StepperState, target: &mut CairoTarget) {
    let ctx = target.context().clone();
    let size: Size<f64> = target.size().into();
    let pressed = state.pressed.get();
    let (horizontal, main) = match state.orientation {
        Orientation::Vertical => (false, size.y),
        _ => (true, size.x),
    };
    let segment = Pixels::new(main / 3.0);
    let value = state.value.get();
    let pill = Rect::from_size(size.with_unit()).inset(Pixels::new(0.5));
    let corner = Pixels::new(CORNER.as_f32());

    // Body.
    let _ = target.fill_rect(FillRect::new(pill, palette::TRACK, Alpha::OPAQUE).with_corner_radius(corner));
    let _ = target.stroke_rect(StrokeRect::new(pill, palette::GRIP, Pixels::new(1.0f32), Alpha::OPAQUE).with_corner_radius(corner));

    // Pressed segment highlight, clipped to the pill's corner.
    if pressed != 0 {
        let index = segment_index(state.orientation, pressed);
        let segment_rect = if horizontal {
            Rect::from_xywh((segment * index).as_f64(), 0.0, segment.as_f64(), size.y)
        } else {
            Rect::from_xywh(0.0, (segment * index).as_f64(), size.x, segment.as_f64())
        };
        with_rounded_clip(target, pill, CORNER, |target| {
            let _ = target.fill_rect(FillRect::new(segment_rect, state.accent, Alpha::new(0.35)));
        });
    }

    // Dividers between the segments.
    for divider in 1..3 {
        let edge = (segment * f64::from(divider)).as_f64();
        let divider_line = if horizontal {
            line(edge, 6.0, edge, size.y - 6.0)
        } else {
            line(6.0, edge, size.x - 6.0, edge)
        };
        let _ = target.stroke_polyline(StrokePolyline::new(divider_line, palette::LABEL, Pixels::new(1.0f32), Alpha::new(0.35)));
    }

    // Glyphs - dimmed when their bound is reached. Vertical stacks
    // [+] over [-], horizontal runs [-] then [+].
    font(&ctx, 16.0, FontWeight::Bold);
    let (first, second, first_ink, second_ink) = match state.orientation {
        Orientation::Vertical => ("+", "−", glyph_ink(state, 1), glyph_ink(state, -1)),
        _ => ("−", "+", glyph_ink(state, -1), glyph_ink(state, 1)),
    };
    palette::LABEL.apply_alpha(&ctx, first_ink);
    text_centered(&ctx, first, segment_center(state.orientation, 0, segment, size));
    palette::LABEL.apply_alpha(&ctx, second_ink);
    text_centered(&ctx, second, segment_center(state.orientation, 2, segment, size));

    // Value.
    font(&ctx, 15.0, FontWeight::Bold);
    let text = (state.format.borrow())(value);
    palette::INK.apply(&ctx);
    text_centered(&ctx, &text, segment_center(state.orientation, 1, segment, size));
}

/// The segment position along the main axis: `0` = first, `1` =
/// value, `2` = last.
fn segment_index(orientation: Orientation, pressed: i32) -> f64 {
    match (orientation, pressed.signum()) {
        (Orientation::Vertical, 1) => 0.0,
        (Orientation::Vertical, -1) => 2.0,
        (_, -1) => 0.0,
        _ => 2.0,
    }
}

/// The center point of segment `index` (`0..=2`) along the axis.
fn segment_center(orientation: Orientation, index: usize, segment: Pixels, size: Size<f64>) -> Vec2<Pixels> {
    let middle = (segment * (index as f64 + 0.5)).as_f64();
    let center = size.half().with_unit::<Pixels>();
    match orientation {
        Orientation::Vertical => Vec2::new(center.x, middle),
        _ => Vec2::new(middle, center.y),
    }
}

/// The glyph alpha: dimmed when the segment's bound is reached.
fn glyph_ink(state: &StepperState, delta: i32) -> Alpha {
    let at_bound = match delta.signum() {
        -1 => state.value.get() <= state.range.min,
        1 => state.value.get() >= state.range.max,
        _ => false,
    };
    Alpha::new(if at_bound { 0.25 } else { 0.85 })
}

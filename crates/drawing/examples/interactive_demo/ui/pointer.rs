//! Pointer controllers — hover motion, press/release hit-testing and
//! widget drags, all in logical canvas space via `canvas_point`.
//!
//! Three controllers with distinct jobs: `EventControllerMotion` is
//! pointer-only hover tracking (touch has no hover), `GestureClick`
//! handles taps on both devices, and `GestureDrag` runs the value
//! drags — it tracks its own sequence, so touch drags work where
//! `EventControllerMotion` sees only the pointer.

use std::time::Duration;

use gtk4::DrawingArea;
use gtk4::EventControllerMotion;
use gtk4::EventSequenceState;
use gtk4::GestureDrag;
use gtk4::prelude::*;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_geometry::Vec2;

use crate::input::apply_drag;
use crate::input::canvas_point;
use crate::input::hit_at;
use crate::model::ACCENT_SLOTS;
use crate::model::Hit;
use crate::scene::Specs;
use crate::scene::specs;
use crate::ui::state::Ui;

/// Whether the hit is a value-drag widget — those claim the sequence
/// in `drag-begin`, everything else falls through to `GestureClick`.
fn is_draggable(hit: Option<Hit>) -> bool {
    matches!(hit, Some(Hit::Slider | Hit::Dial | Hit::Fader | Hit::Drawbar | Hit::Wheel))
}

/// The frame's specs built in logical space — the same basis
/// `hit_at` tests against.
fn logical_specs<'a>(demo: &crate::model::Demo) -> Specs<'a> {
    specs(demo, Duration::ZERO, "", &[], ScaleFactor::ONE)
}

/// Wires hover tracking, press/release hit-testing and drags on the
/// drawing `area` to `ui`.
pub fn connect_pointer(area: &DrawingArea, ui: &Ui) {
    let motion = EventControllerMotion::new();
    motion.connect_motion({
        let demo = ui.demo.clone();
        let area = area.clone();
        let zoom = ui.zoom.clone();
        move |_, x, y| {
            let mut d = demo.borrow_mut();
            let point = canvas_point(&area, zoom.get(), Vec2::<Pixels>::new(x, y));
            let s = logical_specs(&d);
            d.hover = hit_at(&s, point);
            area.queue_draw();
        }
    });
    motion.connect_leave({
        let demo = ui.demo.clone();
        let area = area.clone();
        move |_| {
            demo.borrow_mut().hover = None;
            area.queue_draw();
        }
    });
    area.add_controller(motion);

    let drag = GestureDrag::new();
    drag.connect_drag_begin({
        let demo = ui.demo.clone();
        let area = area.clone();
        let zoom = ui.zoom.clone();
        move |gesture, x, y| {
            let mut d = demo.borrow_mut();
            let point = canvas_point(&area, zoom.get(), Vec2::<Pixels>::new(x, y));
            let s = logical_specs(&d);
            let hit = hit_at(&s, point);
            if is_draggable(hit) {
                d.pressed = hit;
                apply_drag(&mut d, &s, point);
                gesture.set_state(EventSequenceState::Claimed);
            }
            area.queue_draw();
        }
    });
    drag.connect_drag_update({
        let demo = ui.demo.clone();
        let area = area.clone();
        let zoom = ui.zoom.clone();
        move |gesture, dx, dy| {
            if let Some((start_x, start_y)) = gesture.start_point() {
                let mut d = demo.borrow_mut();
                let point = canvas_point(&area, zoom.get(), Vec2::<Pixels>::new(start_x + dx, start_y + dy));
                let s = logical_specs(&d);
                apply_drag(&mut d, &s, point);
                area.queue_draw();
            }
        }
    });
    drag.connect_drag_end({
        let demo = ui.demo.clone();
        let area = area.clone();
        move |_, _, _| {
            let mut d = demo.borrow_mut();
            if is_draggable(d.pressed) {
                d.pressed = None;
            }
            area.queue_draw();
        }
    });
    area.add_controller(drag);

    let click = gtk4::GestureClick::new();
    click.connect_pressed({
        let demo = ui.demo.clone();
        let area = area.clone();
        let zoom = ui.zoom.clone();
        move |_, _, x, y| {
            let mut d = demo.borrow_mut();
            let s = logical_specs(&d);
            d.pressed = hit_at(&s, canvas_point(&area, zoom.get(), Vec2::<Pixels>::new(x, y)));
            area.queue_draw();
        }
    });
    click.connect_released({
        let demo = ui.demo.clone();
        let area = area.clone();
        let zoom = ui.zoom.clone();
        move |_, _, x, y| {
            let mut d = demo.borrow_mut();
            let point = canvas_point(&area, zoom.get(), Vec2::<Pixels>::new(x, y));
            let s = logical_specs(&d);
            let released_on = hit_at(&s, point);
            if released_on == d.pressed {
                match released_on {
                    Some(Hit::Toggle) => d.toggle_on = !d.toggle_on,
                    Some(Hit::Check) => d.check_on = !d.check_on,
                    Some(Hit::Play) => d.status_on = !d.status_on,
                    Some(Hit::Minus) => d.pages -= 1,
                    Some(Hit::Plus) => d.pages += 1,
                    _ => {}
                }
            }
            if let Some(ix) = s.segmented.segment_at(point) {
                d.accent = ACCENT_SLOTS[ix];
            }
            d.pressed = None;
            area.queue_draw();
        }
    });
    area.add_controller(click);
}

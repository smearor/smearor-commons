//! Pointer controllers — hover motion, press/release hit-testing and
//! slider/dial drags, all in logical canvas space via `canvas_point`.

use std::time::Duration;

use gtk4::DrawingArea;
use gtk4::EventControllerMotion;
use gtk4::prelude::*;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_geometry::Vec2;

use crate::input::canvas_point;
use crate::input::hit_at;
use crate::model::ACCENT_SLOTS;
use crate::model::Hit;
use crate::scene::specs;
use crate::ui::state::Ui;

/// Wires hover tracking and press/release hit-testing on the drawing
/// `area` to `ui`: drags update slider/dial, releases on a hit toggle
/// the widget, segment picks swap the accent.
pub fn connect_pointer(area: &DrawingArea, ui: &Ui) {
    let motion = EventControllerMotion::new();
    motion.connect_motion({
        let demo = ui.demo.clone();
        let area = area.clone();
        let zoom = ui.zoom.clone();
        move |_, x, y| {
            let mut d = demo.borrow_mut();
            let point = canvas_point(&area, zoom.get(), Vec2::<Pixels>::new(x, y));
            match d.pressed {
                Some(Hit::Slider) => {
                    let s = specs(&d, Duration::ZERO, "", &[], ScaleFactor::ONE);
                    d.slider = s.slider.fraction_at(point).clamped();
                }
                Some(Hit::Dial) => {
                    let s = specs(&d, Duration::ZERO, "", &[], ScaleFactor::ONE);
                    d.dial = s.dial.value_at(point).clamped();
                }
                _ => {}
            }
            let s = specs(&d, Duration::ZERO, "", &[], ScaleFactor::ONE);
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

    let click = gtk4::GestureClick::new();
    click.connect_pressed({
        let demo = ui.demo.clone();
        let area = area.clone();
        let zoom = ui.zoom.clone();
        move |_, _, x, y| {
            let mut d = demo.borrow_mut();
            let s = specs(&d, Duration::ZERO, "", &[], ScaleFactor::ONE);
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
            let s = specs(&d, Duration::ZERO, "", &[], ScaleFactor::ONE);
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

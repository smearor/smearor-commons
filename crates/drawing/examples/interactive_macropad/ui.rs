//! The Adwaita application window — a drawing area fit-scaling the
//! pad canvas, pointer controllers for hover/press/click routing,
//! the animation tick, and the raster `draw_func`.

use gtk4::DrawingArea;
use gtk4::EventControllerMotion;
use gtk4::GestureClick;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use libadwaita::prelude::*;
use smearor_commons_buffer::BgraPremultiplied;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_drawing::ViewSurface;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_geometry::Size;
use smearor_commons_geometry::Vec2;

use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

/// The raster frame cache — the pad buffer must outlive every cairo
/// reference: `set_source_surface` leaves a pattern holding the
/// surface alive inside GTK's `Context` past `paint()`, so a fresh
/// per-draw buffer would free memory cairo still touches on teardown.
/// Cached, its memory stays valid for the app's lifetime.
type FrameCache = Rc<RefCell<Option<PixelBuffer<BgraPremultiplied>>>>;

use crate::input::key_at;
use crate::input::numpad_cell_at;
use crate::input::view_fit;
use crate::layout::CANVAS;
use crate::model::BADGE_KEY;
use crate::model::MPRIS_KEY;
use crate::model::NUMPAD_KEY;
use crate::model::Pad;
use crate::model::TOGGLE_KEYS;
use crate::scene::render_pad;

/// Builds the Adwaita window and wires the pad's input and rendering.
pub fn build_ui(app: &adw::Application) {
    adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);

    let pad = Rc::new(RefCell::new(Pad::new()));
    let zoom = Rc::new(Cell::new(ScaleFactor::new(1.6)));
    let start = Instant::now();

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("smearor-commons-drawing — interactive macropad")
        .default_width(720)
        .default_height(500)
        .build();

    let area = DrawingArea::new();
    area.set_vexpand(true);
    area.set_hexpand(true);

    let status = gtk4::Label::builder()
        .label("click keys — bell/lock latch, headphones play/pause, inbox clears, numpad digits hit-test per cell")
        .css_classes(["dim-label"])
        .halign(gtk4::Align::Center)
        .margin_bottom(8)
        .build();
    let root = gtk4::Box::builder().orientation(gtk4::Orientation::Vertical).spacing(4).margin_top(8).build();
    root.append(&status);
    root.append(&area);
    window.set_content(Some(&root));

    let frame: FrameCache = Rc::new(RefCell::new(None));

    connect_pointer(&area, &pad, &zoom);
    add_tick(&area, &pad, start);
    set_draw_func(&area, &pad, &zoom, &frame, start);

    window.present();
}

/// Hover tracking, press/release routing and per-key actions.
fn connect_pointer(area: &DrawingArea, pad: &Rc<RefCell<Pad>>, zoom: &Rc<Cell<ScaleFactor>>) {
    let motion = EventControllerMotion::new();
    motion.connect_motion({
        let pad = pad.clone();
        let area = area.clone();
        let zoom = zoom.clone();
        move |_, x, y| {
            let point = view_fit(&area, zoom.get()).to_child(Vec2::<Pixels>::new(x, y));
            pad.borrow_mut().hover = key_at(point);
            area.queue_draw();
        }
    });
    motion.connect_leave({
        let pad = pad.clone();
        let area = area.clone();
        move |_| {
            pad.borrow_mut().hover = None;
            area.queue_draw();
        }
    });
    area.add_controller(motion);

    let click = GestureClick::new();
    click.connect_pressed({
        let pad = pad.clone();
        let area = area.clone();
        let zoom = zoom.clone();
        move |_, _, x, y| {
            let point = view_fit(&area, zoom.get()).to_child(Vec2::<Pixels>::new(x, y));
            let mut p = pad.borrow_mut();
            p.pressed = key_at(point);
            if p.pressed == Some(NUMPAD_KEY) {
                p.numpad_pressed = numpad_cell_at(point);
            }
            area.queue_draw();
        }
    });
    click.connect_released({
        let pad = pad.clone();
        let area = area.clone();
        let zoom = zoom.clone();
        move |_, _, x, y| {
            let point = view_fit(&area, zoom.get()).to_child(Vec2::<Pixels>::new(x, y));
            let mut p = pad.borrow_mut();
            if key_at(point) == p.pressed {
                match p.pressed {
                    Some(i) if TOGGLE_KEYS.contains(&i) => p.toggled[i] = !p.toggled[i],
                    Some(MPRIS_KEY) => p.playing = !p.playing,
                    Some(BADGE_KEY) => p.unread = 0,
                    _ => {}
                }
            }
            p.pressed = None;
            p.numpad_pressed = None;
            area.queue_draw();
        }
    });
    area.add_controller(click);
}

/// The animation tick — mpris position, unread growth.
fn add_tick(area: &DrawingArea, pad: &Rc<RefCell<Pad>>, start: Instant) {
    area.add_tick_callback({
        let pad = pad.clone();
        move |area, _clock| {
            pad.borrow_mut().tick(start.elapsed());
            area.queue_draw();
            glib::ControlFlow::Continue
        }
    });
}

/// The raster `draw_func` — renders the pad at `CANVAS × zoom` into
/// the cached frame buffer and blits through a `ViewSurface` over its
/// memory.
fn set_draw_func(area: &DrawingArea, pad: &Rc<RefCell<Pad>>, zoom: &Rc<Cell<ScaleFactor>>, frame: &FrameCache, start: Instant) {
    area.set_draw_func({
        let pad = pad.clone();
        let zoom = zoom.clone();
        let frame = frame.clone();
        move |area, ctx, _w, _h| {
            let z = zoom.get();
            let f = view_fit(area, z);
            let device = Size::new((f64::from(CANVAS.x) * z.as_f64()) as u32, (f64::from(CANVAS.y) * z.as_f64()) as u32);
            let mut guard = frame.borrow_mut();
            if guard.as_ref().is_none_or(|b| b.size() != device) {
                *guard = Some(PixelBuffer::<BgraPremultiplied>::new(device));
            }
            let buffer = guard.as_mut().expect("frame just ensured");
            if render_pad(buffer, &pad.borrow(), start.elapsed(), z).is_ok()
                && let Ok(view) = ViewSurface::new(buffer.view_mut())
                && ctx.set_source_surface(view.surface(), f.offset.x, f.offset.y).is_ok()
            {
                let _ = ctx.paint();
            }
        }
    });
}

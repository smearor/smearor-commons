//! The Adwaita application window — a `ToolbarView` hosting the header
//! bar (title, scale/fps sliders, screenshot button) over the hint and
//! action rows and the drawing area, plus pointer controllers for
//! hover/press/click routing, the animation tick and the rate-limited
//! raster `draw_func`.

use gtk4::DrawingArea;
use gtk4::EventControllerMotion;
use gtk4::GestureClick;
use gtk4::Label;
use gtk4::Scale;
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
use smearor_commons_timing::FrameLimiter;
use smearor_commons_timing::FrameRate;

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
use crate::input::span_index_at;
use crate::input::view_fit;
use crate::layout::CANVAS;
use crate::layout::SPAN_KEYS;
use crate::model::BADGE_KEY;
use crate::model::MPRIS_KEY;
use crate::model::Pad;
use crate::model::TOGGLE_KEYS;
use crate::scene::render_pad;
use crate::screenshot::screenshot;

/// The static configuration of a header-bar slider — the GTK `Scale`
/// stays untyped; callers map values into domain types in `on_value`.
struct SliderSpec {
    /// The caption shown left of the slider.
    label: &'static str,
    /// Lower bound of the `Scale` range.
    from: f64,
    /// Upper bound of the `Scale` range.
    to: f64,
    /// Step increment between positions.
    step: f64,
    /// Initial position.
    initial: f64,
}

/// The pad-zoom slider — values map to `ScaleFactor`.
const SCALE_SLIDER: SliderSpec = SliderSpec {
    label: "scale",
    from: 0.5,
    to: 3.0,
    step: 0.05,
    initial: 1.6,
};

/// The frame-cap slider — values map to `FrameRate`.
const FPS_SLIDER: SliderSpec = SliderSpec {
    label: "fps",
    from: 5.0,
    to: 120.0,
    step: 5.0,
    initial: 60.0,
};

/// Span member labels — the quadrant cells in row-major member order.
const SPAN_NAMES: [&str; 4] = ["term", "web", "files", "mail"];

/// A labeled header-bar slider reporting each change through `on_value`.
fn header_slider(spec: &SliderSpec, on_value: impl Fn(f64) + 'static) -> gtk4::Box {
    let row = gtk4::Box::builder().orientation(gtk4::Orientation::Horizontal).spacing(6).build();
    row.append(&Label::builder().label(spec.label).css_classes(["dim-label"]).build());
    let slider = Scale::with_range(gtk4::Orientation::Horizontal, spec.from, spec.to, spec.step);
    slider.set_value(spec.initial);
    slider.set_size_request(110, -1);
    slider.connect_value_changed(move |s| on_value(s.value()));
    row.append(&slider);
    row
}

/// Builds the header bar — the window title, the scale and fps sliders
/// and the screenshot button; the fps slider feeds `limiter`,
/// screenshots report through `status`.
fn build_toolbar(pad: &Rc<RefCell<Pad>>, zoom: &Rc<Cell<ScaleFactor>>, limiter: &Rc<FrameLimiter>, area: &DrawingArea, status: &Label, start: Instant) -> adw::HeaderBar {
    let header = adw::HeaderBar::new();
    header.set_title_widget(Some(&adw::WindowTitle::new("interactive macropad", "smearor-commons-drawing")));

    header.pack_start(&header_slider(&SCALE_SLIDER, {
        let zoom = zoom.clone();
        let area = area.clone();
        move |v| {
            zoom.set(ScaleFactor::new(v));
            area.queue_draw();
        }
    }));
    header.pack_start(&header_slider(&FPS_SLIDER, {
        let limiter = limiter.clone();
        move |v| limiter.set_rate(FrameRate::new(v))
    }));

    let shot_btn = gtk4::Button::builder().label("screenshot").build();
    shot_btn.connect_clicked({
        let pad = pad.clone();
        let zoom = zoom.clone();
        let status = status.clone();
        move |_| {
            match screenshot(&pad.borrow(), start.elapsed(), zoom.get()) {
                Ok(name) => status.set_label(&format!("saved {name}")),
                Err(e) => status.set_label(&format!("screenshot failed: {e}")),
            }
        }
    });
    header.pack_end(&shot_btn);
    header
}

/// Builds the Adwaita window and wires the pad's input and rendering.
pub fn build_ui(app: &adw::Application) {
    adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceDark);

    let pad = Rc::new(RefCell::new(Pad::new()));
    let zoom = Rc::new(Cell::new(ScaleFactor::new(SCALE_SLIDER.initial)));
    let limiter = Rc::new(FrameLimiter::new(FrameRate::DEFAULT));
    let frame: FrameCache = Rc::new(RefCell::new(None));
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

    let status = Label::builder().label("").css_classes(["dim-label"]).halign(gtk4::Align::Center).build();
    let root = gtk4::Box::builder()
        .orientation(gtk4::Orientation::Vertical)
        .spacing(4)
        .margin_top(8)
        .margin_bottom(8)
        .build();
    root.append(
        &Label::builder()
            .label("click keys — bell/lock latch, headphones play/pause, inbox clears, the 2×2 span quadrant selects its member key")
            .css_classes(["dim-label"])
            .halign(gtk4::Align::Center)
            .build(),
    );
    root.append(&status);
    root.append(&area);

    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.add_top_bar(&build_toolbar(&pad, &zoom, &limiter, &area, &status, start));
    toolbar_view.set_content(Some(&root));
    window.set_content(Some(&toolbar_view));

    connect_pointer(&area, &pad, &zoom, &status);
    add_tick(&area, &pad, start);
    set_draw_func(&area, &pad, &zoom, &limiter, &frame, start);

    window.present();
}

/// The action line for a released key — what the click just did.
fn describe_action(p: &Pad, key: usize, member: Option<u32>) -> String {
    match key {
        i if TOGGLE_KEYS.contains(&i) => {
            let name = if i == 1 { "mute" } else { "lock" };
            format!("{name} {}", if p.toggled[i] { "on" } else { "off" })
        }
        MPRIS_KEY => if p.playing { "mpris playing" } else { "mpris paused" }.to_string(),
        BADGE_KEY => "inbox cleared".to_string(),
        _ if SPAN_KEYS.contains(&key) => {
            let name = member.map(|m| SPAN_NAMES[m as usize]).unwrap_or("?");
            if member == p.span_selected {
                format!("span key {name} selected")
            } else {
                format!("span key {name} deselected")
            }
        }
        _ => format!("key {key} pressed"),
    }
}

/// Hover tracking, press/release routing and per-key actions — every
/// triggered action reports through `status`.
fn connect_pointer(area: &DrawingArea, pad: &Rc<RefCell<Pad>>, zoom: &Rc<Cell<ScaleFactor>>, status: &Label) {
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
            pad.borrow_mut().pressed = key_at(point);
            area.queue_draw();
        }
    });
    click.connect_released({
        let pad = pad.clone();
        let area = area.clone();
        let zoom = zoom.clone();
        let status = status.clone();
        move |_, _, x, y| {
            let point = view_fit(&area, zoom.get()).to_child(Vec2::<Pixels>::new(x, y));
            let mut p = pad.borrow_mut();
            if key_at(point) == p.pressed
                && let Some(key) = p.pressed
            {
                match key {
                    i if TOGGLE_KEYS.contains(&i) => p.toggled[i] = !p.toggled[i],
                    MPRIS_KEY => p.playing = !p.playing,
                    BADGE_KEY => p.unread = 0,
                    _ => {}
                }
                let member = span_index_at(point);
                // Span members resolve to their `span_index` — a
                // second click on the selected member deselects.
                if let Some(member) = member {
                    p.span_selected = (p.span_selected != Some(member)).then_some(member);
                }
                status.set_label(&describe_action(&p, key, member));
            }
            p.pressed = None;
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
/// the cached frame buffer, gated by `limiter` (a due frame re-renders,
/// a skipped one re-blits the cached surface through `ViewSurface`).
fn set_draw_func(area: &DrawingArea, pad: &Rc<RefCell<Pad>>, zoom: &Rc<Cell<ScaleFactor>>, limiter: &Rc<FrameLimiter>, frame: &FrameCache, start: Instant) {
    area.set_draw_func({
        let pad = pad.clone();
        let zoom = zoom.clone();
        let limiter = limiter.clone();
        let frame = frame.clone();
        move |area, ctx, _w, _h| {
            let z = zoom.get();
            let f = view_fit(area, z);
            let device = Size::new((f64::from(CANVAS.x) * z.as_f64()) as u32, (f64::from(CANVAS.y) * z.as_f64()) as u32);
            let mut guard = frame.borrow_mut();
            if guard.as_ref().is_none_or(|b| b.size() != device) {
                *guard = Some(PixelBuffer::<BgraPremultiplied>::new(device));
                limiter.invalidate();
            }
            let buffer = guard.as_mut().expect("frame just ensured");
            if limiter.acquire()
                && render_pad(buffer, &pad.borrow(), start.elapsed(), z).is_ok()
                && let Ok(view) = ViewSurface::new(buffer.view_mut())
                && ctx.set_source_surface(view.surface(), f.offset.x, f.offset.y).is_ok()
            {
                let _ = ctx.paint();
            }
        }
    });
}

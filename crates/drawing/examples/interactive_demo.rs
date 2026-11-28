//! Interactive demo for smearor-commons-drawing.
//!
//! A live dashboard exercising the **whole** drawing vocabulary: the
//! widget specs respond to pointer input with real `ControlState`
//! transitions (hover/press via the spec `hit` helpers), indicators
//! animate on a GTK tick, and every frame renders on either backend —
//! `CairoTarget` drawing vector-direct into the GTK draw context, or a
//! raster `PixelBuffer` blitted through an `ImageSurface`.
//!
//! Run with:
//! ```sh
//! cargo run --example interactive_demo -p smearor-commons-drawing --features cairo
//! ```

use miette::IntoDiagnostic;
use miette::Result;
use nerd_fonts_rs::NerdFonts;
use nerd_fonts_rs::fonts::label_font;
use nerd_fonts_rs::fonts::nerd_font;
use nerd_fonts_rs::init;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_color::Color;
use smearor_commons_drawing::Badge;
use smearor_commons_drawing::Button;
use smearor_commons_drawing::ButtonShape;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::Callout;
use smearor_commons_drawing::Checkbox;
use smearor_commons_drawing::Dial;
use smearor_commons_drawing::FillSectors;
use smearor_commons_drawing::IconButton;
use smearor_commons_drawing::IconInput;
use smearor_commons_drawing::Meter;
use smearor_commons_drawing::PageDots;
use smearor_commons_drawing::Panel;
use smearor_commons_drawing::ScrollBar;
use smearor_commons_drawing::SegmentGauge;
use smearor_commons_drawing::SegmentedControl;
use smearor_commons_drawing::Slider;
use smearor_commons_drawing::Sparkline;
use smearor_commons_drawing::Spinner;
use smearor_commons_drawing::StatusDot;
use smearor_commons_drawing::Stepper;
use smearor_commons_drawing::StrokeBezier;
use smearor_commons_drawing::StrokeSectors;
use smearor_commons_drawing::Toggle;
use smearor_commons_drawing::image_surface_from_buffer;
use smearor_commons_drawing::prelude::*;
use smearor_commons_geometry::Annulus;
use smearor_commons_geometry::Arc;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::RotationRad;
use smearor_commons_geometry::Size;
use smearor_commons_geometry::Vec2;

use gtk4::Align;
use gtk4::Application;
use gtk4::ApplicationWindow;
use gtk4::Box;
use gtk4::DrawingArea;
use gtk4::Label;
use gtk4::Orientation as GtkOrientation;
use gtk4::Scale;
use gtk4::ToggleButton;
use gtk4::glib;
use gtk4::prelude::*;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

const APP_ID: &str = "io.smearor.commons_drawing.interactive_demo";

/// Logical canvas — the dashboard is laid out for this size and
/// centered inside the drawing area.
const CANVAS: Size<u32> = Size::new(880, 560);
const PAGES: usize = 5;

const ACCENTS: [Color<f64>; 3] = [
    Color::<f64>::new(0.25, 0.55, 0.95), // blue
    Color::<f64>::new(0.15, 0.75, 0.45), // green
    Color::<f64>::new(0.95, 0.65, 0.15), // amber
];
const ACCENT_LABELS: [&str; 3] = ["Blue", "Green", "Amber"];
const TRACK: Color<f64> = Color::<f64>::new(0.16, 0.18, 0.22);
const BACKGROUND: Color<f64> = Color::<f64>::new(0.05, 0.06, 0.09);
const LABEL_COLOR: Color<u8> = Color::<u8>::new(125, 135, 155);
const CAPTION_COLOR: Color<u8> = Color::<u8>::new(160, 170, 195);

/// Which dashboard element the pointer is over — the hit-test result
/// that maps onto `ControlState` and click actions.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Hit {
    Apply,
    Play,
    Toggle,
    Check,
    Minus,
    Plus,
    Slider,
    Dial,
}

/// The live dashboard state — pointer status plus the values the
/// widgets and indicators share.
struct Demo {
    /// Slider value driving meter, gauge, scrollbar and sparkline.
    slider: f64,
    /// Dial value driving the segment gauge.
    dial: f64,
    /// Eased toggle position, moving toward `toggle_on`.
    toggle: f64,
    toggle_on: bool,
    /// Eased checkbox fraction, moving toward `check_on`.
    checked: f64,
    check_on: bool,
    /// Selected accent in the segmented control.
    accent_ix: usize,
    /// Stepper counter — pages the dots and feeds the badge.
    pages: i64,
    /// Status dot enabled via the play button.
    status_on: bool,
    hover: Option<Hit>,
    pressed: Option<Hit>,
}

impl Demo {
    fn accent(&self) -> Color<f64> {
        ACCENTS[self.accent_ix]
    }
    fn page(&self) -> usize {
        self.pages.rem_euclid(PAGES as i64) as usize
    }
}

/// The spec set for one frame — geometry is the single source of
/// truth for rendering *and* hit-testing.
struct Specs<'a> {
    panel: Panel,
    title: &'a str,
    button: Button<'a>,
    icon_button: IconButton<'a>,
    toggle: Toggle,
    checkbox: Checkbox,
    segmented: SegmentedControl<'a>,
    stepper: Stepper<'a>,
    slider: Slider,
    dial: Dial,
    scrollbar: ScrollBar,
    meter: Meter,
    segment_gauge: SegmentGauge,
    spinner: Spinner,
    status_dot: StatusDot,
    page_dots: PageDots,
    badge: Badge<'a>,
    callout: Callout<'a>,
    sparkline: Sparkline<'a>,
    gauge: Gauge,
    sectors: FillSectors,
    sector_outlines: StrokeSectors,
    swoosh: StrokeBezier,
    progress: ProgressBar,
}

fn resolve_codepoint(name: &str) -> Option<char> {
    NerdFonts::codepoint(name).map(|c| c.as_char())
}

/// Builds every spec for this frame — `state`/`accent`/shared values
/// flow in exactly once, so `scene` is pure trait calls.
fn specs<'a>(demo: &Demo, secs: f64, badge_label: &'a str, samples: &'a [f64], z: f64) -> Specs<'a> {
    let accent = demo.accent();
    let w = f64::from(CANVAS.x);
    // Logical → device: raster renders at `CANVAS * z`, all coords are scaled.
    let px = |v: f64| Pixels::new((v * z) as f32);
    let pt = |x: f64, y: f64| Vec2::<Pixels>::new(x * z, y * z);
    let r = |x: f64, y: f64, w: f64, h: f64| Rect::new(pt(x, y), pt(w, h));
    let c = |x: f64, y: f64, radius: f64| Circle::new(pt(x, y), radius * z);
    let ann = |x: f64, y: f64, inner: f64, outer: f64| Annulus::new(pt(x, y), inner * z, outer * z);
    let state_of = |hit: Hit| {
        if demo.pressed == Some(hit) {
            ControlState::Pressed
        } else if demo.hover == Some(hit) {
            ControlState::Hovered
        } else {
            ControlState::Normal
        }
    };
    let stepper_state = match (demo.pressed, demo.hover) {
        (Some(p @ (Hit::Minus | Hit::Plus)), h) if h == Some(p) => ControlState::Pressed,
        (_, h @ Some(Hit::Minus | Hit::Plus)) if h.is_some() => ControlState::Hovered,
        _ => ControlState::Normal,
    };

    let mut specs = Specs {
        panel: Panel::new(r(12.0, 12.0, w - 24.0, 536.0), Color::<f64>::new(0.08, 0.10, 0.14))
            .with_border(Color::<f64>::new(0.20, 0.23, 0.30), px(1.0))
            .with_corner_radius(px(10.0))
            .with_title_height(px(30.0)),
        title: "smearor commons drawing — widget playground",
        button: Button::new(r(40.0, 68.0, 100.0, 34.0), "Apply", state_of(Hit::Apply), accent).with_corner_radius(px(8.0)),
        icon_button: IconButton::new(r(152.0, 68.0, 34.0, 34.0), ButtonShape::Circle, IconInput::Named("nf-fa-play"), state_of(Hit::Play), accent)
            .with_resolver(&resolve_codepoint),
        toggle: Toggle::new(r(198.0, 71.0, 60.0, 28.0), Fraction::new(demo.toggle), state_of(Hit::Toggle), accent, TRACK),
        checkbox: Checkbox::new(r(272.0, 70.0, 30.0, 30.0), Fraction::new(demo.checked), state_of(Hit::Check), accent),
        segmented: SegmentedControl::new(
            r(318.0, 68.0, 190.0, 34.0),
            Orientation::Horizontal,
            &ACCENT_LABELS,
            demo.accent_ix,
            ControlState::Normal,
            accent,
        ),
        stepper: Stepper::new(r(524.0, 68.0, 172.0, 34.0), demo.pages, stepper_state, accent),
        slider: Slider::new(
            r(40.0, 168.0, 280.0, 20.0),
            Orientation::Horizontal,
            Fraction::new(demo.slider),
            state_of(Hit::Slider),
            accent,
            TRACK,
        ),
        dial: Dial::new(
            c(395.0, 178.0, 26.0),
            Arc::new(RotationRad::new(-2.4), RotationRad::new(4.8)),
            Fraction::new(demo.dial),
            state_of(Hit::Dial),
            accent,
            TRACK,
            px(4.0),
        ),
        scrollbar: ScrollBar::new(
            r(460.0, 175.0, 220.0, 12.0),
            Orientation::Horizontal,
            Fraction::new(demo.slider),
            Fraction::new(0.25),
            ControlState::Normal,
            accent,
            TRACK,
        ),
        meter: Meter::new(r(40.0, 256.0, 180.0, 18.0), Orientation::Horizontal, 16, px(2.0), Fraction::new(demo.slider), accent, TRACK),
        segment_gauge: SegmentGauge::new(ann(300.0, 264.0, 15.0, 27.0), Arc::FULL, 14, RotationRad::new(0.06), Fraction::new(demo.dial), accent, TRACK),
        spinner: Spinner::new(c(375.0, 264.0, 14.0), RotationRad::new(secs * 2.4), Fraction::new(0.28), accent, px(3.5)).with_track(TRACK),
        status_dot: StatusDot::new(c(445.0, 264.0, 8.0), if demo.status_on { accent } else { TRACK }),
        page_dots: PageDots::new(r(480.0, 256.0, 90.0, 16.0), PAGES, demo.page(), accent, TRACK),
        badge: Badge::new(c(615.0, 264.0, 13.0), badge_label, accent, Color::<f64>::new(1.0, 1.0, 1.0)),
        callout: Callout::new(r(700.0, 166.0, 140.0, 36.0), pt(770.0, 156.0), "try the widgets", ControlState::Normal, accent).with_corner_radius(px(8.0)),
        sparkline: Sparkline::new(r(410.0, 352.0, 190.0, 52.0), samples, accent, px(1.8)).with_fill(accent.fade(0.18)),
        gauge: Gauge::new(
            Vec2::<Pixels, f32>::new((90.0 * z) as f32, (390.0 * z) as f32),
            Pixels::new((36.0 * z) as f32),
            Pixels::new((7.0 * z) as f32),
            Fraction::new(demo.slider),
            accent,
            TRACK,
        ),
        sectors: FillSectors::new(
            ann(225.0, 390.0, 20.0, 38.0),
            Arc::FULL,
            8,
            RotationRad::new(0.05),
            &[accent, accent.fade(0.55), Color::<f64>::new(0.85, 0.25, 0.5), Color::<f64>::new(0.3, 0.8, 0.8)],
            1.0,
        ),
        sector_outlines: StrokeSectors::new(
            ann(325.0, 390.0, 20.0, 38.0),
            Arc::FULL,
            8,
            RotationRad::new(0.05),
            &[accent, Color::<f64>::new(0.9, 0.3, 0.5), Color::<f64>::new(0.35, 0.8, 0.8)],
            px(1.5),
            1.0,
        ),
        swoosh: StrokeBezier::new(vec![pt(650.0, 445.0), pt(690.0, 335.0), pt(760.0, 445.0), pt(830.0, 340.0)], accent.fade(0.8), px(2.5), 1.0),
        progress: ProgressBar::new(Fraction::new(demo.slider), accent, px(4.0)),
    };
    specs.button.font = label_font();
    specs.icon_button.font = nerd_font();
    specs.segmented.font = label_font();
    specs.stepper.font = label_font();
    specs.badge.font = label_font();
    specs.callout.font = label_font();
    specs
}

/// Left-aligned section caption.
fn caption<T: DrawTextOps>(t: &mut T, text: &str, x: f64, baseline_y: f64, z: f64) -> Result<(), T::Error> {
    t.draw_text(
        label_font().or_else(nerd_font),
        Vec2::<Pixels, f32>::new((x * z) as f32, (baseline_y * z) as f32),
        text,
        Pixels::new((11.0 * z) as f32),
        CAPTION_COLOR,
    )
}

/// Widget tag centered under a control — measured via `text_extent`.
fn tag<T: DrawTextOps>(t: &mut T, text: &str, center_x: f64, baseline_y: f64, z: f64) -> Result<(), T::Error> {
    let font = label_font().or_else(nerd_font);
    let size = Pixels::new((9.5 * z) as f32);
    let extent = t.text_extent(font, text, size)?;
    let pen = Vec2::<Pixels, f32>::new((center_x * z - extent.x / 2.0) as f32, (baseline_y * z) as f32);
    t.draw_text(font, pen, text, size, LABEL_COLOR)
}

/// Renders the dashboard — identical on both backends, only the
/// target differs.
fn scene<T: DrawOps>(t: &mut T, demo: &Demo, secs: f64, z: f64) -> Result<(), T::Error> {
    t.fill_background(BACKGROUND)?;
    let badge_label = demo.pages.to_string();
    let samples: Vec<f64> = (0..64)
        .map(|i| (secs * 1.4 + i as f64 * 0.35).sin() * 0.6 + (secs * 0.7 + i as f64 * 0.13).cos() * 0.4 + 1.0)
        .collect();
    let s = specs(demo, secs, &badge_label, &samples, z);

    t.draw_panel(s.panel)?;
    t.draw_text_centered(
        label_font().or_else(nerd_font),
        s.title,
        Pixels::new((27.0 * z) as f32),
        Pixels::new((12.0 * z) as f32),
        CAPTION_COLOR,
    )?;

    caption(t, "controls", 40.0, 58.0, z)?;
    t.draw_button(s.button)?;
    t.draw_icon_button(s.icon_button)?;
    t.draw_toggle(s.toggle)?;
    t.draw_checkbox(s.checkbox)?;
    t.draw_segmented(s.segmented)?;
    t.draw_stepper(s.stepper)?;
    tag(t, "button", 90.0, 124.0, z)?;
    tag(t, "icon button", 169.0, 124.0, z)?;
    tag(t, "toggle", 228.0, 124.0, z)?;
    tag(t, "checkbox", 287.0, 124.0, z)?;
    tag(t, "segmented control", 413.0, 124.0, z)?;
    tag(t, "stepper", 610.0, 124.0, z)?;

    caption(t, "adjust", 40.0, 152.0, z)?;
    t.draw_slider(s.slider)?;
    t.draw_dial(s.dial)?;
    t.draw_scrollbar(s.scrollbar)?;
    t.draw_callout(s.callout)?;
    tag(t, "slider", 180.0, 208.0, z)?;
    tag(t, "dial", 395.0, 216.0, z)?;
    tag(t, "scroll bar", 570.0, 208.0, z)?;
    tag(t, "callout", 770.0, 216.0, z)?;

    caption(t, "indicators", 40.0, 240.0, z)?;
    t.draw_meter(s.meter)?;
    t.draw_segment_gauge(s.segment_gauge)?;
    t.draw_spinner(s.spinner)?;
    t.draw_status_dot(if demo.status_on {
        s.status_dot.with_halo(s.badge.color.fade(0.15 + 0.25 * (0.5 + 0.5 * (secs * 2.0).sin())))
    } else {
        s.status_dot
    })?;
    t.draw_page_dots(s.page_dots)?;
    t.draw_badge(s.badge)?;
    tag(t, "meter", 130.0, 292.0, z)?;
    tag(t, "segment gauge", 300.0, 302.0, z)?;
    tag(t, "spinner", 375.0, 292.0, z)?;
    tag(t, "status dot", 445.0, 292.0, z)?;
    tag(t, "page dots", 525.0, 288.0, z)?;
    tag(t, "badge", 615.0, 292.0, z)?;

    caption(t, "primitives", 40.0, 336.0, z)?;
    t.draw_gauge(s.gauge)?;
    t.fill_sectors(s.sectors)?;
    t.stroke_sectors(s.sector_outlines)?;
    t.draw_sparkline(s.sparkline)?;
    t.stroke_bezier(s.swoosh)?;
    tag(t, "gauge", 90.0, 442.0, z)?;
    tag(t, "fill sectors", 225.0, 444.0, z)?;
    tag(t, "stroke sectors", 325.0, 444.0, z)?;
    tag(t, "sparkline", 505.0, 418.0, z)?;
    tag(t, "stroke bezier", 740.0, 452.0, z)?;

    tag(t, "progress bar", 440.0, 534.0, z)?;
    t.draw_progress_bar(s.progress)
}

/// Maps a canvas point onto the widget it hits — the same `hit`
/// helpers consumers use for pointer routing.
fn hit_at(specs: &Specs<'_>, point: Vec2<Pixels>) -> Option<Hit> {
    if specs.slider.hit(point) {
        return Some(Hit::Slider);
    }
    if specs.dial.hit(point) {
        return Some(Hit::Dial);
    }
    if specs.button.hit(point) {
        return Some(Hit::Apply);
    }
    if specs.icon_button.hit(point) {
        return Some(Hit::Play);
    }
    if specs.toggle.bounds.contains(&point) {
        return Some(Hit::Toggle);
    }
    if specs.checkbox.hit(point) {
        return Some(Hit::Check);
    }
    if specs.stepper.minus_hit(point) {
        return Some(Hit::Minus);
    }
    if specs.stepper.plus_hit(point) {
        return Some(Hit::Plus);
    }
    None
}

/// Pointer at `(x, y)` in widget coordinates → canvas coordinates,
/// undoing the centering offset and the zoom factor.
fn canvas_point(area: &DrawingArea, zoom: f64, x: f64, y: f64) -> Vec2<Pixels> {
    let (dx, dy) = (
        (f64::from(area.width()) - f64::from(CANVAS.x) * zoom) / 2.0,
        (f64::from(area.height()) - f64::from(CANVAS.y) * zoom) / 2.0,
    );
    Vec2::<Pixels>::new((x - dx.max(0.0)) / zoom, (y - dy.max(0.0)) / zoom)
}

fn main() -> Result<glib::ExitCode> {
    gtk4::init().into_diagnostic()?;
    init().into_diagnostic()?;

    // Headless frame dump for verification: `DEMO_DUMP=/tmp/frame.png`.
    if let Ok(path) = std::env::var("DEMO_DUMP") {
        let demo = Demo {
            slider: 0.62,
            dial: 0.45,
            toggle: 0.7,
            toggle_on: true,
            checked: 1.0,
            check_on: true,
            accent_ix: 0,
            pages: 2,
            status_on: true,
            hover: Some(Hit::Toggle),
            pressed: None,
        };
        let z = std::env::var("DEMO_ZOOM").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0);
        if let Some(png) = screenshot(&demo, 1.25, !path.ends_with(".raster.png"), z) {
            let _ = std::fs::write(&path, &png);
        }
        return Ok(glib::ExitCode::SUCCESS);
    }

    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    Ok(app.run())
}

/// Renders the current frame to PNG bytes on the active backend —
/// the same `scene` the drawing area shows.
/// Renders the scene at the current zoom — WYSIWYG with the live view:
/// raster goes through the same device-resolution path, cairo draws
/// its vector scene scaled into a `CANVAS * z` surface.
fn screenshot(demo: &Demo, secs: f64, cairo_backend: bool, z: f64) -> Option<Vec<u8>> {
    let device = Size::new((f64::from(CANVAS.x) * z) as u32, (f64::from(CANVAS.y) * z) as u32);
    if cairo_backend {
        let surface = cairo::ImageSurface::create(cairo::Format::ARgb32, device.x as i32, device.y as i32).ok()?;
        let ctx = cairo::Context::new(&surface).ok()?;
        ctx.scale(z, z);
        let mut target = CairoTarget::new(&ctx, CANVAS);
        scene(&mut target, demo, secs, 1.0).ok()?;
        let mut out = Vec::new();
        surface.write_to_png(&mut out).ok()?;
        Some(out)
    } else {
        let mut buffer = PixelBuffer::new(device);
        scene(&mut buffer, demo, secs, z).ok()?;
        let surface = image_surface_from_buffer(&buffer).ok()?;
        let mut out = Vec::new();
        surface.write_to_png(&mut out).ok()?;
        Some(out)
    }
}

fn build_ui(app: &Application) {
    let demo = Rc::new(RefCell::new(Demo {
        slider: 0.62,
        dial: 0.45,
        toggle: 0.0,
        toggle_on: false,
        checked: 0.0,
        check_on: true,
        accent_ix: 0,
        pages: 2,
        status_on: true,
        hover: None,
        pressed: None,
    }));
    let backend_cairo = Rc::new(RefCell::new(true));
    let zoom = Rc::new(Cell::new(1.0_f64));
    let start = Instant::now();

    let window = ApplicationWindow::builder()
        .application(app)
        .title("smearor-commons-drawing — interactive playground")
        .default_width(940)
        .default_height(700)
        .build();
    window.connect_close_request({
        let app = app.clone();
        move |_| {
            app.quit();
            glib::Propagation::Proceed
        }
    });

    let root = Box::builder()
        .orientation(GtkOrientation::Vertical)
        .spacing(6)
        .margin_top(10)
        .margin_bottom(10)
        .margin_start(10)
        .margin_end(10)
        .build();

    let header = Box::builder().orientation(GtkOrientation::Horizontal).spacing(12).halign(Align::Center).build();
    header.append(&Label::builder().label("interactive playground").css_classes(["title-2"]).build());

    let area = DrawingArea::new();
    area.set_vexpand(true);
    area.set_hexpand(true);

    let raster_btn = ToggleButton::builder().label("raster").build();
    let cairo_btn = ToggleButton::builder().label("cairo").active(true).build();
    cairo_btn.set_group(Some(&raster_btn));
    raster_btn.connect_toggled({
        let backend_cairo = backend_cairo.clone();
        let area = area.clone();
        move |b| {
            *backend_cairo.borrow_mut() = !b.is_active();
            area.queue_draw();
        }
    });
    header.append(&raster_btn);
    header.append(&cairo_btn);

    header.append(&Label::builder().label("scale").css_classes(["dim-label"]).build());
    let scale_slider = Scale::with_range(GtkOrientation::Horizontal, 0.5, 2.0, 0.05);
    scale_slider.set_value(1.0);
    scale_slider.set_size_request(150, -1);
    scale_slider.connect_value_changed({
        let zoom = zoom.clone();
        let area = area.clone();
        move |s| {
            zoom.set(s.value());
            area.queue_draw();
        }
    });
    header.append(&scale_slider);

    let status = Label::builder().label("").css_classes(["dim-label"]).halign(Align::Center).build();
    let shot_btn = gtk4::Button::builder().label("screenshot").build();
    shot_btn.connect_clicked({
        let demo = demo.clone();
        let backend_cairo = backend_cairo.clone();
        let zoom = zoom.clone();
        let status = status.clone();
        move |_| {
            let cairo_backend = *backend_cairo.borrow();
            let z = zoom.get();
            let name = if cairo_backend {
                "interactive_demo_cairo.png"
            } else {
                "interactive_demo_raster.png"
            };
            match screenshot(&demo.borrow(), start.elapsed().as_secs_f64(), cairo_backend, z).and_then(|png| std::fs::write(name, png).ok()) {
                Some(()) => status.set_label(&format!("saved {name}")),
                None => status.set_label(&format!("could not write {name}")),
            }
        }
    });
    header.append(&shot_btn);
    root.append(&header);
    root.append(
        &Label::builder()
            .label("click the toggle, checkbox, stepper and segments — drag slider and dial")
            .css_classes(["dim-label"])
            .halign(Align::Center)
            .build(),
    );
    root.append(&status);
    root.append(&area);
    window.set_child(Some(&root));

    // -- pointer: hover -------------------------------------------------------
    let motion = gtk4::EventControllerMotion::new();
    motion.connect_motion({
        let demo = demo.clone();
        let area = area.clone();
        let zoom = zoom.clone();
        move |_, x, y| {
            let mut d = demo.borrow_mut();
            let point = canvas_point(&area, zoom.get(), x, y);
            match d.pressed {
                Some(Hit::Slider) => {
                    let s = specs(&d, 0.0, "", &[], 1.0);
                    d.slider = s.slider.fraction_at(point).clamped().as_f64();
                }
                Some(Hit::Dial) => {
                    let s = specs(&d, 0.0, "", &[], 1.0);
                    d.dial = s.dial.value_at(point).clamped().as_f64();
                }
                _ => {}
            }
            let s = specs(&d, 0.0, "", &[], 1.0);
            d.hover = hit_at(&s, point);
            area.queue_draw();
        }
    });
    motion.connect_leave({
        let demo = demo.clone();
        let area = area.clone();
        move |_| {
            demo.borrow_mut().hover = None;
            area.queue_draw();
        }
    });
    area.add_controller(motion);

    // -- pointer: press/release ----------------------------------------------
    let click = gtk4::GestureClick::new();
    click.connect_pressed({
        let demo = demo.clone();
        let area = area.clone();
        let zoom = zoom.clone();
        move |_, _, x, y| {
            let mut d = demo.borrow_mut();
            let s = specs(&d, 0.0, "", &[], 1.0);
            d.pressed = hit_at(&s, canvas_point(&area, zoom.get(), x, y));
            area.queue_draw();
        }
    });
    click.connect_released({
        let demo = demo.clone();
        let area = area.clone();
        let zoom = zoom.clone();
        move |_, _, x, y| {
            let mut d = demo.borrow_mut();
            let point = canvas_point(&area, zoom.get(), x, y);
            let s = specs(&d, 0.0, "", &[], 1.0);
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
                d.accent_ix = ix;
            }
            d.pressed = None;
            area.queue_draw();
        }
    });
    area.add_controller(click);

    // -- animation + eased widget positions -----------------------------------
    area.add_tick_callback({
        let demo = demo.clone();
        move |area, _clock| {
            let mut d = demo.borrow_mut();
            d.toggle += (f64::from(u8::from(d.toggle_on)) - d.toggle) * 0.18;
            d.checked += (f64::from(u8::from(d.check_on)) - d.checked) * 0.18;
            drop(d);
            area.queue_draw();
            glib::ControlFlow::Continue
        }
    });

    // -- the frame ------------------------------------------------------------
    area.set_draw_func({
        let demo = demo.clone();
        let backend_cairo = backend_cairo.clone();
        let zoom = zoom.clone();
        move |area, ctx, _width, _height| {
            let secs = start.elapsed().as_secs_f64();
            let demo = demo.borrow();
            let z = zoom.get();
            let (dx, dy) = (
                (f64::from(area.width()) - f64::from(CANVAS.x) * z) / 2.0,
                (f64::from(area.height()) - f64::from(CANVAS.y) * z) / 2.0,
            );

            if *backend_cairo.borrow() {
                if ctx.save().is_ok() {
                    ctx.translate(dx.max(0.0), dy.max(0.0));
                    ctx.scale(z, z);
                    let mut target = CairoTarget::new(ctx, CANVAS);
                    let _ = scene(&mut target, &demo, secs, 1.0);
                    let _ = ctx.restore();
                }
                return;
            }

            // Raster at device resolution — `scene` scales the specs
            // by `z`, so the blit is 1:1 and stays crisp at any zoom.
            let device = Size::new((f64::from(CANVAS.x) * z) as u32, (f64::from(CANVAS.y) * z) as u32);
            let mut buffer = PixelBuffer::new(device);
            let _ = scene(&mut buffer, &demo, secs, z);
            if let Ok(surface) = image_surface_from_buffer(&buffer)
                && ctx.set_source_surface(&surface, dx.max(0.0), dy.max(0.0)).is_ok()
            {
                let _ = ctx.paint();
            }
        }
    });

    window.present();
}

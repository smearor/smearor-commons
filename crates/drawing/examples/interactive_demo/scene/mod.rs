//! The dashboard scene — spec construction, damage diffing and the
//! trait-call sequence both backends render identically.

mod damage;
mod input;
mod specs;
mod stats;

pub use input::SceneInput;
pub use specs::Specs;
pub use specs::specs;
pub use stats::dump_stats;

use nerd_fonts_rs::fonts::label_font;
use nerd_fonts_rs::fonts::nerd_font;
use smearor_commons_drawing::prelude::*;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_geometry::Size;
use smearor_commons_geometry::Vec2;

use std::time::Duration;

use crate::model::CANVAS;
use crate::model::Demo;
use crate::model::DemoColor;
use crate::model::color;
use crate::scene::damage::damage;
use crate::scene::specs::sparkline_samples;
use crate::scene::stats::timed;

/// Logical canvas position for captions and tags.
fn pos(x: f64, y: f64) -> Vec2<Pixels> {
    Vec2::<Pixels>::new(x, y)
}

/// Left-aligned section caption.
fn caption<T: DrawTextOps>(t: &mut T, text: &str, at: Vec2<Pixels>, z: ScaleFactor) -> Result<(), T::Error> {
    t.draw_text(
        label_font().or_else(nerd_font),
        Vec2::<Pixels, f32>::new((at.x * z.as_f64()) as f32, (at.y * z.as_f64()) as f32),
        text,
        Pixels::new((11.0 * z.as_f64()) as f32),
        color(DemoColor::Caption),
    )
}

/// Widget tag centered under a control — measured via `text_extent`.
fn tag<T: DrawTextOps>(t: &mut T, text: &str, center: Vec2<Pixels>, z: ScaleFactor) -> Result<(), T::Error> {
    let font = label_font().or_else(nerd_font);
    let size = Pixels::new((9.5 * z.as_f64()) as f32);
    let extent = t.text_extent(font, text, size)?;
    let pen = Vec2::<Pixels, f32>::new((center.x * z.as_f64() - extent.x / 2.0) as f32, (center.y * z.as_f64()) as f32);
    t.draw_text(font, pen, text, size, color(DemoColor::Label))
}

/// The device-pixel canvas `scene` renders into.
fn device_size(z: ScaleFactor) -> Size<u32> {
    Size::new((f64::from(CANVAS.x) * z.as_f64()) as u32, (f64::from(CANVAS.y) * z.as_f64()) as u32)
}

/// Renders the dashboard — identical on both backends, only the
/// target differs. With `prev`, specs are diffed and the draw is
/// clipped to the union of changed regions — returns `Ok(None)` when
/// nothing moved and the previous frame may be reused as-is, else the
/// union of repainted device-pixel regions (the full canvas without
/// `prev`) for the caller's upload.
pub fn scene<T: DrawOps + ClipOps>(
    t: &mut T,
    demo: &Demo,
    secs: Duration,
    z: ScaleFactor,
    prev: Option<&SceneInput>,
) -> Result<Option<Rect<Pixels>>, T::Error> {
    let t_secs = secs.as_secs_f64();
    let badge_label = demo.pages.to_string();
    let samples = sparkline_samples(t_secs);
    let s = specs(demo, secs, &badge_label, &samples, z);
    let device = device_size(z);
    let dirty = match prev {
        None => Rect::new(Vec2::<Pixels>::default(), Vec2::<Pixels>::new(f64::from(device.x), f64::from(device.y))),
        Some(p) => match damage(p, secs, &s, device) {
            None => return Ok(None),
            Some(dirty) => dirty,
        },
    };
    if std::env::var_os("DEMO_DAMAGE_LOG").is_some() {
        println!("damage: {dirty:?}");
    }
    t.push_clip(dirty)?;
    t.fill_background(color(DemoColor::Background))?;
    let drawn = draw_all(t, s, demo, t_secs, z);
    t.pop_clip()?;
    drawn?;
    Ok(Some(dirty))
}

/// The full draw sequence — extracted so `scene` can pop its damage
/// clip on error instead of leaking it onto the target's stack.
fn draw_all<T: DrawOps>(t: &mut T, s: Specs<'_>, demo: &Demo, t_secs: f64, z: ScaleFactor) -> Result<(), T::Error> {
    timed(t, "draw_panel", |t| t.draw_panel(s.panel))?;
    timed(t, "draw_text", |t| {
        t.draw_text_centered(
            label_font().or_else(nerd_font),
            s.title,
            Pixels::new((27.0 * z.as_f64()) as f32),
            Pixels::new((12.0 * z.as_f64()) as f32),
            color(DemoColor::Caption),
        )
    })?;

    timed(t, "caption", |t| caption(t, "controls", pos(40.0, 58.0), z))?;
    timed(t, "draw_button", |t| t.draw_button(s.button))?;
    timed(t, "draw_icon_button", |t| t.draw_icon_button(s.icon_button))?;
    timed(t, "draw_toggle", |t| t.draw_toggle(s.toggle))?;
    timed(t, "draw_checkbox", |t| t.draw_checkbox(s.checkbox))?;
    timed(t, "draw_segmented", |t| t.draw_segmented(s.segmented))?;
    timed(t, "draw_stepper", |t| t.draw_stepper(s.stepper))?;
    timed(t, "tag", |t| tag(t, "button", pos(90.0, 124.0), z))?;
    timed(t, "tag", |t| tag(t, "icon button", pos(169.0, 124.0), z))?;
    timed(t, "tag", |t| tag(t, "toggle", pos(228.0, 124.0), z))?;
    timed(t, "tag", |t| tag(t, "checkbox", pos(287.0, 124.0), z))?;
    timed(t, "tag", |t| tag(t, "segmented control", pos(413.0, 124.0), z))?;
    timed(t, "tag", |t| tag(t, "stepper", pos(610.0, 124.0), z))?;

    timed(t, "caption", |t| caption(t, "adjust", pos(40.0, 152.0), z))?;
    timed(t, "draw_slider", |t| t.draw_slider(s.slider))?;
    timed(t, "draw_dial", |t| t.draw_dial(s.dial))?;
    timed(t, "draw_scrollbar", |t| t.draw_scrollbar(s.scrollbar))?;
    timed(t, "draw_callout", |t| t.draw_callout(s.callout))?;
    timed(t, "draw_slider", |t| t.draw_slider(s.fader))?;
    timed(t, "draw_slider", |t| t.draw_slider(s.drawbar))?;
    timed(t, "draw_wheel", |t| t.draw_wheel(s.wheel))?;
    timed(t, "tag", |t| tag(t, "slider", pos(180.0, 208.0), z))?;
    timed(t, "tag", |t| tag(t, "dial", pos(395.0, 216.0), z))?;
    timed(t, "tag", |t| tag(t, "scroll bar", pos(570.0, 208.0), z))?;
    timed(t, "tag", |t| tag(t, "callout", pos(770.0, 216.0), z))?;
    timed(t, "tag", |t| tag(t, "fader", pos(724.0, 322.0), z))?;
    timed(t, "tag", |t| tag(t, "drawbar", pos(778.0, 322.0), z))?;
    timed(t, "tag", |t| tag(t, "wheel", pos(830.0, 322.0), z))?;

    timed(t, "caption", |t| caption(t, "indicators", pos(40.0, 240.0), z))?;
    timed(t, "draw_meter", |t| t.draw_meter(s.meter))?;
    timed(t, "draw_segment_gauge", |t| t.draw_segment_gauge(s.segment_gauge))?;
    timed(t, "draw_spinner", |t| t.draw_spinner(s.spinner))?;
    timed(t, "draw_status_dot", |t| {
        t.draw_status_dot(if demo.status_on {
            s.status_dot.with_halo(s.badge.color.fade(0.15 + 0.25 * (0.5 + 0.5 * (t_secs * 2.0).sin())))
        } else {
            s.status_dot
        })
    })?;
    timed(t, "draw_page_dots", |t| t.draw_page_dots(s.page_dots))?;
    timed(t, "draw_badge", |t| t.draw_badge(s.badge))?;
    timed(t, "tag", |t| tag(t, "meter", pos(130.0, 292.0), z))?;
    timed(t, "tag", |t| tag(t, "segment gauge", pos(300.0, 302.0), z))?;
    timed(t, "tag", |t| tag(t, "spinner", pos(375.0, 292.0), z))?;
    timed(t, "tag", |t| tag(t, "status dot", pos(445.0, 292.0), z))?;
    timed(t, "tag", |t| tag(t, "page dots", pos(525.0, 288.0), z))?;
    timed(t, "tag", |t| tag(t, "badge", pos(615.0, 292.0), z))?;

    timed(t, "caption", |t| caption(t, "primitives", pos(40.0, 336.0), z))?;
    timed(t, "draw_gauge", |t| t.draw_gauge(s.gauge))?;
    timed(t, "fill_sectors", |t| t.fill_sectors(s.sectors))?;
    timed(t, "stroke_sectors", |t| t.stroke_sectors(s.sector_outlines))?;
    timed(t, "draw_sparkline", |t| t.draw_sparkline(s.sparkline))?;
    timed(t, "stroke_bezier", |t| t.stroke_bezier(s.swoosh))?;
    timed(t, "tag", |t| tag(t, "gauge", pos(90.0, 442.0), z))?;
    timed(t, "tag", |t| tag(t, "fill sectors", pos(225.0, 444.0), z))?;
    timed(t, "tag", |t| tag(t, "stroke sectors", pos(325.0, 444.0), z))?;
    timed(t, "tag", |t| tag(t, "sparkline", pos(505.0, 418.0), z))?;
    timed(t, "tag", |t| tag(t, "stroke bezier", pos(740.0, 452.0), z))?;

    timed(t, "tag", |t| tag(t, "progress bar", pos(440.0, 534.0), z))?;
    timed(t, "draw_progress_bar", |t| t.draw_progress_bar(s.progress))
}

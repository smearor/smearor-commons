//! Indicator keys — Gauge, Meter, Sparkline and the Badge counter.

use smearor_commons_buffer::PixelBuffer;
use smearor_commons_drawing::Badge;
use smearor_commons_drawing::Gauge;
use smearor_commons_drawing::Meter;
use smearor_commons_drawing::Sparkline;
use smearor_commons_drawing::StatusTile;
use smearor_commons_drawing::prelude::*;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_geometry::Vec2;

use std::error::Error;

use crate::layout::KEY;
use crate::model::Pad;
use crate::palette::PadColor;
use crate::palette::color;
use crate::palette::dim;
use crate::palette::label;
use crate::palette::tile_icon;
use crate::scene::bounds;

pub fn gauge_key(k: &mut PixelBuffer, _p: &Pad, secs: f64, z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    let px = KEY.as_f64() * z.as_f64();
    let value = 0.5 + 0.3 * (secs * 0.4).sin();
    k.draw_gauge(Gauge::new(
        Vec2::<Pixels, f32>::new(px as f32 / 2.0, px as f32 * 0.42),
        Pixels::new(px as f32 * 0.26),
        Pixels::new((3.0 * z.as_f64()) as f32),
        Fraction::new(value),
        color(PadColor::Accent),
        color(PadColor::Track),
    ))?;
    let text = format!("{:.0}%", value * 100.0);
    k.draw_text_centered(
        Some(label()),
        &text,
        Pixels::new(px as f32 * 0.44),
        Pixels::new((14.0 * z.as_f64()) as f32),
        color(PadColor::Text),
    )?;
    k.draw_text_centered(
        Some(label()),
        "mem",
        Pixels::new(px as f32 * 0.92),
        Pixels::new((9.0 * z.as_f64()) as f32),
        color(PadColor::Dim),
    )?;
    Ok(())
}

pub fn meter_key(k: &mut PixelBuffer, _p: &Pad, secs: f64, z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    let px = KEY.as_f64() * z.as_f64();
    let signal = 0.5 + 0.4 * (secs * 0.3).sin();
    let bar = Rect::new(Vec2::<Pixels>::new(8.0 * z.as_f64(), px * 0.40), Vec2::<Pixels>::new(px - 16.0 * z.as_f64(), 14.0));
    k.draw_status_tile(StatusTile::new(bounds(z)).with_icon(tile_icon("nf-fa-wifi", true)))?;
    k.draw_meter(Meter::new(
        bar,
        Orientation::Horizontal,
        8,
        Pixels::new((2.0 * z.as_f64()) as f32),
        Fraction::new(signal),
        color(PadColor::Accent),
        color(PadColor::Track),
    ))?;
    let dbm = format!("-{:.0} dBm", 40.0 + 30.0 * (1.0 - signal));
    k.draw_text_centered(
        Some(label()),
        &dbm,
        Pixels::new(px as f32 * 0.88),
        Pixels::new((8.0 * z.as_f64()) as f32),
        color(PadColor::Dim),
    )?;
    Ok(())
}

pub fn badge_key(k: &mut PixelBuffer, p: &Pad, _secs: f64, z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    let px = KEY.as_f64() * z.as_f64();
    k.draw_status_tile(StatusTile::new(bounds(z)).with_icon(tile_icon("nf-fa-envelope", false)).with_line(dim("Inbox")))?;
    if p.unread > 0 {
        let count = p.unread.to_string();
        k.draw_badge(Badge::new(
            Circle::new(Vec2::<Pixels>::new(px * 0.68, px * 0.22), 10.0 * z.as_f64()),
            &count,
            color(PadColor::BadgeInk),
            color(PadColor::BadgeBg),
        ))?;
    }
    Ok(())
}

pub fn sparkline_key(k: &mut PixelBuffer, _p: &Pad, secs: f64, z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    let px = KEY.as_f64() * z.as_f64();
    let samples: Vec<f64> = (0..12).map(|i| 0.5 + 0.35 * (secs * 0.8 + i as f64 * 0.9).sin()).collect();
    let band = Rect::new(
        Vec2::<Pixels>::new(6.0 * z.as_f64(), 18.0 * z.as_f64()),
        Vec2::<Pixels>::new(px - 12.0 * z.as_f64(), 30.0 * z.as_f64()),
    );
    k.draw_text_centered(
        Some(label()),
        "net",
        Pixels::new(px as f32 * 0.14),
        Pixels::new((9.0 * z.as_f64()) as f32),
        color(PadColor::Dim),
    )?;
    k.draw_sparkline(Sparkline::new(band, &samples, color(PadColor::Warn), Pixels::new((1.5 * z.as_f64()) as f32)))?;
    let rate = format!("↑ {:.0} MB/s", 12.0 * (0.5 + 0.5 * (secs * 0.8).sin()));
    k.draw_text_centered(
        Some(label()),
        &rate,
        Pixels::new(px as f32 * 0.78),
        Pixels::new((9.0 * z.as_f64()) as f32),
        color(PadColor::Text),
    )?;
    Ok(())
}

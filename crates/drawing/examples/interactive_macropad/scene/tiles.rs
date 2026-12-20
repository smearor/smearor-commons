//! StatusTile keys — icon + text tiles in 1–4 line layouts, plus the
//! mpris key with its bottom progress bar.

use smearor_commons_buffer::PixelBuffer;
use smearor_commons_drawing::ProgressBar;
use smearor_commons_drawing::StatusTile;
use smearor_commons_drawing::TileText;
use smearor_commons_drawing::prelude::*;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::ScaleFactor;

use std::error::Error;

use crate::model::Pad;
use crate::palette::PadColor;
use crate::palette::color;
use crate::palette::dim;
use crate::palette::label;
use crate::palette::line;
use crate::palette::tile_icon;
use crate::scene::bounds;

pub fn tile_2l(k: &mut PixelBuffer, _p: &Pad, secs: f64, z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    let cpu = 50.0 + 30.0 * (secs * 0.7).sin();
    let value = format!("{cpu:.0}%");
    k.draw_status_tile(
        StatusTile::new(bounds(z))
            .with_icon(tile_icon("nf-fa-microchip", false))
            .with_line(TileText::new(&value, color(PadColor::Text)).with_font(label()))
            .with_line(dim("CPU")),
    )?;
    Ok(())
}

pub fn mute_toggle(k: &mut PixelBuffer, p: &Pad, _secs: f64, z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    let on = p.toggled[1];
    k.draw_status_tile(
        StatusTile::new(bounds(z))
            .with_active(on)
            .with_icon(tile_icon(if on { "nf-fa-bell" } else { "nf-fa-bell_slash" }, on))
            .with_line(TileText::new(if on { "on" } else { "muted" }, if on { color(PadColor::Text) } else { color(PadColor::Dim) }).with_font(label())),
    )?;
    Ok(())
}

pub fn mpris_key(k: &mut PixelBuffer, p: &Pad, _secs: f64, z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    let title = if p.playing { "Midnight City" } else { "paused" };
    k.draw_status_tile(
        StatusTile::new(bounds(z))
            .with_icon(tile_icon(if p.playing { "nf-fa-headphones" } else { "nf-fa-pause" }, p.playing))
            .with_line(TileText::new(title, color(PadColor::Text)).with_font(label()))
            .with_line(dim("M83")),
    )?;
    k.draw_progress_bar(ProgressBar::new(
        Fraction::new(p.track_pos / 240.0),
        color(PadColor::Accent),
        Pixels::new((4.0 * z.as_f64()) as f32),
    ))?;
    Ok(())
}

pub fn tile_4l(k: &mut PixelBuffer, _p: &Pad, secs: f64, z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    let load = format!("load {:.1}", 0.8 + 0.4 * (secs * 0.5).sin());
    k.draw_status_tile(
        StatusTile::new(bounds(z))
            .with_icon(tile_icon("nf-fa-server", false))
            .with_line(line("desk-01"))
            .with_line(dim("up 4d 7h"))
            .with_line(TileText::new(&load, color(PadColor::Dim)).with_font(label()))
            .with_line(dim("18 procs")),
    )?;
    Ok(())
}

pub fn clock_key(k: &mut PixelBuffer, _p: &Pad, secs: f64, z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    let total = secs as u64;
    let time = format!("{:02}:{:02}:{:02}", (total / 3600) % 24, (total / 60) % 60, total % 60);
    k.draw_status_tile(
        StatusTile::new(bounds(z))
            .with_line(TileText::new(&time, color(PadColor::Text)).with_font(label()))
            .with_line(dim("Sa 20. Dez"))
            .with_line(dim("KW 51")),
    )?;
    Ok(())
}

pub fn lock_toggle(k: &mut PixelBuffer, p: &Pad, _secs: f64, z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    let on = p.toggled[14];
    k.draw_status_tile(
        StatusTile::new(bounds(z))
            .with_active(on)
            .with_icon(tile_icon(if on { "nf-fa-lock" } else { "nf-fa-lock_open" }, on))
            .with_line(TileText::new(if on { "locked" } else { "lock" }, if on { color(PadColor::Accent) } else { color(PadColor::Dim) }).with_font(label())),
    )?;
    Ok(())
}

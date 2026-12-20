//! TileGrid keys — cell-partitioned content (stacks, icon matrix,
//! mixed cells, the hit-testable numpad) plus a plain IconGrid.

use smearor_commons_buffer::PixelBuffer;
use smearor_commons_drawing::IconGrid;
use smearor_commons_drawing::TileCell;
use smearor_commons_drawing::TileGrid;
use smearor_commons_drawing::TileText;
use smearor_commons_drawing::prelude::*;
use smearor_commons_geometry::Grid;
use smearor_commons_geometry::ScaleFactor;

use std::error::Error;

use crate::model::Pad;
use crate::palette::PadColor;
use crate::palette::color;
use crate::palette::dim;
use crate::palette::label;
use crate::palette::tile_icon;
use crate::scene::bounds;

pub fn grid_stacks(k: &mut PixelBuffer, _p: &Pad, secs: f64, z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    let wiggle = |phase: f64| format!("{:.0}%", 55.0 + 25.0 * (secs * 0.6 + phase).sin());
    let (cpu, mem, temp) = (wiggle(0.0), wiggle(1.5), wiggle(3.0));
    let cells = [
        TileCell::Stack {
            icon: tile_icon("nf-fa-microchip", false),
            text: TileText::new(&cpu, color(PadColor::Text)).with_font(label()),
        },
        TileCell::Stack {
            icon: tile_icon("nf-fa-memory", false),
            text: TileText::new(&mem, color(PadColor::Text)).with_font(label()),
        },
        TileCell::Stack {
            icon: tile_icon("nf-fa-thermometer_half", false),
            text: TileText::new(&temp, color(PadColor::Text)).with_font(label()),
        },
        TileCell::Stack {
            icon: tile_icon("nf-fa-battery_half", false),
            text: TileText::new("78%", color(PadColor::Dim)).with_font(label()),
        },
    ];
    k.draw_tile_grid(TileGrid::new(bounds(z), Grid::new(2, 2)).with_cells(&cells))?;
    Ok(())
}

pub fn grid_icons(k: &mut PixelBuffer, p: &Pad, _secs: f64, z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    let names = [
        "nf-fa-firefox",
        "nf-fa-folder",
        "nf-fa-terminal",
        "nf-fa-envelope",
        "nf-fa-calendar",
        "nf-fa-gear",
    ];
    let cells: Vec<TileCell> = names.iter().map(|n| TileCell::Icon(tile_icon(n, false))).collect();
    let grid = TileGrid::new(bounds(z), Grid::new(3, 2)).with_cells(&cells).with_active(p.pressed == Some(6));
    k.draw_tile_grid(grid)?;
    Ok(())
}

pub fn grid_mixed(k: &mut PixelBuffer, _p: &Pad, _secs: f64, z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    let cells = [
        TileCell::Stack {
            icon: tile_icon("nf-fa-wifi", true),
            text: dim("wlan"),
        },
        TileCell::Text(TileText::new("12", color(PadColor::Text)).with_font(label())),
        TileCell::Empty,
        TileCell::Icon(tile_icon("nf-fa-bluetooth", true)),
    ];
    k.draw_tile_grid(TileGrid::new(bounds(z), Grid::new(2, 2)).with_cells(&cells))?;
    Ok(())
}

pub fn numpad(k: &mut PixelBuffer, p: &Pad, _secs: f64, z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    const DIGITS: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];
    let cells: Vec<TileCell> = DIGITS
        .iter()
        .enumerate()
        .map(|(i, digit)| {
            let lit = p.numpad_pressed == Some(i as u32);
            TileCell::Text(TileText::new(digit, if lit { color(PadColor::Accent) } else { color(PadColor::Dim) }).with_font(label()))
        })
        .collect();
    k.draw_tile_grid(TileGrid::new(bounds(z), Grid::new(3, 3)).with_cells(&cells))?;
    Ok(())
}

pub fn icongrid(k: &mut PixelBuffer, _p: &Pad, _secs: f64, _z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    let resolve = |name: &str| nerd_fonts_rs::NerdFonts::codepoint(name).map(|c| c.as_char());
    let icons: [&str; 4] = ["nf-fa-play", "nf-fa-pause", "nf-fa-stop", "nf-fa-forward"];
    k.draw_icon_grid(IconGrid::new(
        nerd_fonts_rs::fonts::nerd_font().expect("nerd font embedded"),
        &icons,
        Grid::new(2, 2),
        true,
        &resolve,
    ))?;
    Ok(())
}

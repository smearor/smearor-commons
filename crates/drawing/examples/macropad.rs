//! MacroPad simulation — a 5×3 sheet of 72px keys rendered with draw
//! specs on the raster backend, mirroring what `graphic_only` plugin
//! widgets produce on physical MacroPad buttons.
//!
//! Run with:
//! ```sh
//! cargo run --example macropad -p smearor-commons-drawing --features png
//! ```
//!
//! Writes `macropad.png`.

use miette::IntoDiagnostic;
use miette::Result;
use nerd_fonts_rs::NerdFonts;
use nerd_fonts_rs::fonts::label_font;
use nerd_fonts_rs::fonts::nerd_font;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_buffer::Rgba;
use smearor_commons_color::Color;
use smearor_commons_drawing::Badge;
use smearor_commons_drawing::Gauge;
use smearor_commons_drawing::IconGrid;
use smearor_commons_drawing::Meter;
use smearor_commons_drawing::ProgressBar;
use smearor_commons_drawing::Sparkline;
use smearor_commons_drawing::StatusTile;
use smearor_commons_drawing::TileCell;
use smearor_commons_drawing::TileGrid;
use smearor_commons_drawing::TileIcon;
use smearor_commons_drawing::TileText;
use smearor_commons_drawing::prelude::*;
use smearor_commons_geometry::Circle;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Grid;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::Size;
use smearor_commons_geometry::Vec2;
use std::error::Error;

/// Key edge length — the Stream Deck's 72px LCD cell.
const KEY: u32 = 72;
const GAP: u32 = 10;
const MARGIN: u32 = 14;
const COLS: u32 = 5;

const KEY_BG: Color<f64> = Color::<f64>::new(0.07, 0.07, 0.09);
const SHEET_BG: Color<f64> = Color::<f64>::new(0.02, 0.02, 0.03);
const ACCENT: Color<f64> = Color::<f64>::new(0.38, 0.68, 0.98);
const TEXT: Color<f64> = Color::<f64>::new(0.94, 0.94, 0.94);
const DIM: Color<f64> = Color::<f64>::new(0.55, 0.55, 0.58);
const TRACK: Color<f64> = Color::<f64>::new(0.16, 0.16, 0.18);
const WARN: Color<f64> = Color::<f64>::new(0.95, 0.55, 0.25);

fn key_bounds() -> Rect<Pixels> {
    Rect::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(f64::from(KEY), f64::from(KEY)))
}

/// Resolves a `nf-*` icon name to its codepoint.
fn icon(name: &str) -> char {
    NerdFonts::codepoint(name).map(|c| c.as_char()).unwrap_or('?')
}

fn tile_icon(name: &str) -> TileIcon<'static> {
    TileIcon::new(icon(name)).with_font(nerd_font().expect("nerd font embedded")).with_color(ACCENT)
}

fn line(text: &str) -> TileText<'_> {
    TileText::new(text, TEXT).with_font(label_font().expect("label font embedded"))
}

fn dim(text: &str) -> TileText<'_> {
    TileText::new(text, DIM).with_font(label_font().expect("label font embedded"))
}

type Scene = fn(&mut PixelBuffer<Rgba>) -> Result<(), Box<dyn Error>>;

// --- Row 1: StatusTile line layouts -----------------------------------

fn tile_two_lines(t: &mut PixelBuffer<Rgba>) -> Result<(), Box<dyn Error>> {
    t.draw_status_tile(
        StatusTile::new(key_bounds())
            .with_icon(tile_icon("nf-fa-microchip"))
            .with_line(line("42%"))
            .with_line(dim("CPU")),
    )?;
    Ok(())
}

fn tile_one_line(t: &mut PixelBuffer<Rgba>) -> Result<(), Box<dyn Error>> {
    t.draw_status_tile(StatusTile::new(key_bounds()).with_icon(tile_icon("nf-fa-bell_slash")).with_line(dim("muted")))?;
    Ok(())
}

fn tile_three_lines(t: &mut PixelBuffer<Rgba>) -> Result<(), Box<dyn Error>> {
    t.draw_status_tile(
        StatusTile::new(key_bounds())
            .with_icon(tile_icon("nf-fa-music"))
            .with_line(line("Nights"))
            .with_line(dim("Frank Ocean"))
            .with_line(dim("Blonde")),
    )?;
    Ok(())
}

fn tile_four_lines(t: &mut PixelBuffer<Rgba>) -> Result<(), Box<dyn Error>> {
    t.draw_status_tile(
        StatusTile::new(key_bounds())
            .with_icon(tile_icon("nf-fa-server"))
            .with_line(line("desk-01"))
            .with_line(dim("up 4d 7h"))
            .with_line(dim("load 0.8"))
            .with_line(dim("18 procs")),
    )?;
    Ok(())
}

fn tile_text_only(t: &mut PixelBuffer<Rgba>) -> Result<(), Box<dyn Error>> {
    t.draw_status_tile(
        StatusTile::new(key_bounds())
            .with_line(line("12:34"))
            .with_line(dim("Sa 20. Dez"))
            .with_line(dim("KW 51")),
    )?;
    Ok(())
}

// --- Row 2: TileGrid + IconGrid ---------------------------------------

fn grid_stacks(t: &mut PixelBuffer<Rgba>) -> Result<(), Box<dyn Error>> {
    let font = label_font().expect("label font embedded");
    let stack = |name: &str, text: &'static str| TileCell::Stack {
        icon: tile_icon(name),
        text: TileText::new(text, TEXT).with_font(font),
    };
    let cells = [
        stack("nf-fa-microchip", "42%"),
        stack("nf-fa-memory", "67%"),
        stack("nf-fa-thermometer_half", "51°"),
        stack("nf-fa-battery_half", "78%"),
    ];
    t.draw_tile_grid(TileGrid::new(key_bounds(), Grid::new(2, 2)).with_cells(&cells))?;
    Ok(())
}

fn grid_icons(t: &mut PixelBuffer<Rgba>) -> Result<(), Box<dyn Error>> {
    let cells = [
        TileCell::Icon(tile_icon("nf-fa-firefox")),
        TileCell::Icon(tile_icon("nf-fa-folder")),
        TileCell::Icon(tile_icon("nf-fa-terminal")),
        TileCell::Icon(tile_icon("nf-fa-envelope")),
        TileCell::Icon(tile_icon("nf-fa-calendar")),
        TileCell::Icon(tile_icon("nf-fa-gear")),
    ];
    t.draw_tile_grid(TileGrid::new(key_bounds(), Grid::new(3, 2)).with_cells(&cells))?;
    Ok(())
}

fn grid_mixed(t: &mut PixelBuffer<Rgba>) -> Result<(), Box<dyn Error>> {
    let cells = [
        TileCell::Stack {
            icon: tile_icon("nf-fa-wifi"),
            text: dim("wlan"),
        },
        TileCell::Text(TileText::new("12", TEXT).with_font(label_font().expect("label font embedded"))),
        TileCell::Empty,
        TileCell::Icon(tile_icon("nf-fa-bluetooth")),
    ];
    t.draw_tile_grid(TileGrid::new(key_bounds(), Grid::new(2, 2)).with_cells(&cells))?;
    Ok(())
}

fn grid_numpad(t: &mut PixelBuffer<Rgba>) -> Result<(), Box<dyn Error>> {
    let font = label_font().expect("label font embedded");
    let cells: Vec<TileCell> = (1..=9)
        .map(|n| TileCell::Text(TileText::new(Box::leak(n.to_string().into_boxed_str()), TEXT).with_font(font)))
        .collect();
    t.draw_tile_grid(TileGrid::new(key_bounds(), Grid::new(3, 3)).with_cells(&cells))?;
    Ok(())
}

fn icongrid_2x2(t: &mut PixelBuffer<Rgba>) -> Result<(), Box<dyn Error>> {
    let resolve = |name: &str| NerdFonts::codepoint(name).map(|c| c.as_char());
    let icons: [&str; 4] = ["nf-fa-play", "nf-fa-pause", "nf-fa-stop", "nf-fa-forward"];
    t.draw_icon_grid(IconGrid::new(nerd_font().expect("nerd font embedded"), &icons, Grid::new(2, 2), true, &resolve))?;
    Ok(())
}

// --- Row 3: indicators + composites -----------------------------------

fn gauge_key(t: &mut PixelBuffer<Rgba>) -> Result<(), Box<dyn Error>> {
    t.draw_gauge(Gauge::new(
        Vec2::<Pixels, f32>::new(KEY as f32 / 2.0, KEY as f32 * 0.42),
        Pixels::new(KEY as f32 * 0.26),
        Pixels::new(3.0),
        Fraction::new(0.67),
        ACCENT,
        TRACK,
    ))?;
    t.draw_text_centered(label_font(), "67%", Pixels::new(KEY as f32 * 0.44), Pixels::new(14.0), TEXT)?;
    t.draw_text_centered(label_font(), "mem", Pixels::new(KEY as f32 * 0.92), Pixels::new(9.0), DIM)?;
    Ok(())
}

fn mpris_key(t: &mut PixelBuffer<Rgba>) -> Result<(), Box<dyn Error>> {
    t.draw_status_tile(
        StatusTile::new(key_bounds())
            .with_icon(tile_icon("nf-fa-headphones"))
            .with_line(line("Midnight City"))
            .with_line(dim("M83")),
    )?;
    t.draw_progress_bar(ProgressBar::new(Fraction::new(0.35), ACCENT, Pixels::new(4.0)))?;
    Ok(())
}

fn badge_key(t: &mut PixelBuffer<Rgba>) -> Result<(), Box<dyn Error>> {
    t.draw_status_tile(StatusTile::new(key_bounds()).with_icon(tile_icon("nf-fa-envelope")).with_line(dim("Inbox")))?;
    t.draw_badge(Badge::new(
        Circle::new(Vec2::<Pixels>::new(KEY as f64 * 0.5, KEY as f64 * 0.72), 11.0),
        "5",
        Color::<f64>::new(0.98, 0.72, 0.72),
        Color::<f64>::new(0.45, 0.10, 0.14),
    ))?;
    Ok(())
}

fn meter_key(t: &mut PixelBuffer<Rgba>) -> Result<(), Box<dyn Error>> {
    let bar = Rect::new(Vec2::<Pixels>::new(8.0, KEY as f64 * 0.40), Vec2::<Pixels>::new(KEY as f64 - 16.0, 14.0));
    t.draw_status_tile(StatusTile::new(key_bounds()).with_icon(tile_icon("nf-fa-wifi")))?;
    t.draw_meter(Meter::new(bar, Orientation::Horizontal, 8, Pixels::new(2.0), Fraction::new(0.75), ACCENT, TRACK))?;
    t.draw_text_centered(label_font(), "-58 dBm", Pixels::new(KEY as f32 * 0.88), Pixels::new(8.0), DIM)?;
    Ok(())
}

fn sparkline_key(t: &mut PixelBuffer<Rgba>) -> Result<(), Box<dyn Error>> {
    static SAMPLES: &[f64] = &[0.3, 0.5, 0.4, 0.7, 0.6, 0.9, 0.75, 0.55, 0.8, 0.65, 0.5, 0.7];
    let band = Rect::new(Vec2::<Pixels>::new(6.0, 18.0), Vec2::<Pixels>::new(KEY as f64 - 12.0, 30.0));
    t.draw_text_centered(label_font(), "net", Pixels::new(KEY as f32 * 0.14), Pixels::new(9.0), DIM)?;
    t.draw_sparkline(Sparkline::new(band, SAMPLES, WARN, Pixels::new(1.5)))?;
    t.draw_text_centered(label_font(), "↑ 12 MB/s", Pixels::new(KEY as f32 * 0.78), Pixels::new(9.0), TEXT)?;
    Ok(())
}

fn main() -> Result<()> {
    let scenes: [(&str, Scene); 15] = [
        ("tile-2l", tile_two_lines),
        ("tile-1l", tile_one_line),
        ("tile-3l", tile_three_lines),
        ("tile-4l", tile_four_lines),
        ("tile-text", tile_text_only),
        ("grid-stacks", grid_stacks),
        ("grid-icons", grid_icons),
        ("grid-mixed", grid_mixed),
        ("grid-pad", grid_numpad),
        ("icongrid", icongrid_2x2),
        ("gauge", gauge_key),
        ("mpris", mpris_key),
        ("badge", badge_key),
        ("meter", meter_key),
        ("sparkline", sparkline_key),
    ];

    let rows = scenes.len() as u32 / COLS;
    let sheet = Size::new(MARGIN * 2 + COLS * KEY + (COLS - 1) * GAP, MARGIN * 2 + rows * KEY + (rows - 1) * GAP);
    let mut pad = PixelBuffer::<Rgba>::new(sheet);
    pad.fill_background(SHEET_BG).into_diagnostic()?;

    for (index, (name, scene)) in scenes.iter().enumerate() {
        let (col, row) = (index as u32 % COLS, index as u32 / COLS);
        let mut key = PixelBuffer::<Rgba>::new(Size::new(KEY, KEY));
        key.fill_background(KEY_BG).into_diagnostic()?;
        scene(&mut key).map_err(|error| miette::miette!("key {name} failed: {error}"))?;
        let dest = Rect::new(
            Vec2::<Pixels>::new(f64::from(MARGIN + col * (KEY + GAP)), f64::from(MARGIN + row * (KEY + GAP))),
            Vec2::<Pixels>::new(f64::from(KEY), f64::from(KEY)),
        );
        pad.draw_buffer(&key, dest).into_diagnostic()?;
    }

    pad.dump_png("macropad.png").into_diagnostic()?;
    println!("wrote macropad.png ({}x{})", sheet.x, sheet.y);
    Ok(())
}

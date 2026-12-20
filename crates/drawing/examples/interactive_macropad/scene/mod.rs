//! The pad scene — per-key buffers blitted into the sheet like the
//! hardware's per-LCD rasters.

mod grids;
mod meters;
mod tiles;

use smearor_commons_buffer::BgraPremultiplied;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_color::Alpha;
use smearor_commons_drawing::FillRect;
use smearor_commons_drawing::prelude::*;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_geometry::Size;
use smearor_commons_geometry::Vec2;

use std::error::Error;
use std::time::Duration;

use crate::layout::KEY;
use crate::layout::KEYS;
use crate::layout::key_rect;
use crate::model::Pad;
use crate::palette::PadColor;
use crate::palette::color;

/// One key's render target — Rgba buffers, the `draw_buffer` blit
/// accepts for the BgraPremultiplied sheet.
pub type Scene = fn(&mut PixelBuffer, &Pad, f64, ScaleFactor) -> Result<(), Box<dyn Error>>;

/// The 15 key scenes in row-major pad order.
const SCENES: [Scene; KEYS] = [
    tiles::tile_2l,
    tiles::mute_toggle,
    tiles::mpris_key,
    tiles::tile_4l,
    tiles::clock_key,
    grids::grid_stacks,
    grids::grid_icons,
    grids::grid_mixed,
    grids::numpad,
    grids::icongrid,
    meters::gauge_key,
    meters::meter_key,
    meters::badge_key,
    meters::sparkline_key,
    tiles::lock_toggle,
];

/// The key-local bounds every scene renders into — device pixels.
pub fn bounds(z: ScaleFactor) -> Rect<Pixels> {
    Rect::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(KEY.as_f64() * z.as_f64(), KEY.as_f64() * z.as_f64()))
}

/// Bezel fill + hover overlay before the scene draws its specs.
fn key_bg(key: &mut PixelBuffer, pad: &Pad, index: usize, z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    let pressed = pad.pressed == Some(index);
    key.fill_background(if pressed { color(PadColor::KeyPressBg) } else { color(PadColor::KeyBg) })?;
    if pad.hover == Some(index) && !pressed {
        key.fill_rect(FillRect::new(bounds(z), color(PadColor::Hover), Alpha::new(0.04)))?;
    }
    Ok(())
}

/// Renders the whole pad into `pad_buffer` — every key is its own
/// buffer, blitted into the sheet like the hardware's per-LCD rasters.
pub fn render_pad(pad_buffer: &mut PixelBuffer<BgraPremultiplied>, pad: &Pad, secs: Duration, z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    pad_buffer.fill_background(color(PadColor::SheetBg))?;
    let key_px = (KEY.as_f64() * z.as_f64()) as u32;
    for (index, scene) in SCENES.iter().enumerate() {
        let mut key = PixelBuffer::new(Size::new(key_px, key_px));
        key_bg(&mut key, pad, index, z)?;
        scene(&mut key, pad, secs.as_secs_f64(), z)?;
        let cell = key_rect(index).expect("index < capacity");
        let dest = Rect::new(
            Vec2::<Pixels>::new(cell.min.x * z.as_f64(), cell.min.y * z.as_f64()),
            Vec2::<Pixels>::new(cell.size.x * z.as_f64(), cell.size.y * z.as_f64()),
        );
        pad_buffer.draw_buffer(&key, dest)?;
    }
    Ok(())
}

//! The pad scene — per-key buffers blitted into the sheet like the
//! hardware's per-LCD rasters.

mod grids;
mod meters;
mod span;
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
use crate::layout::SPAN_KEYS;
use crate::layout::SPAN_SHAPE;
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
    span::span_member,
    span::span_member,
    grids::grid_stacks,
    grids::grid_icons,
    grids::grid_mixed,
    span::span_member,
    span::span_member,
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
        if SPAN_KEYS.contains(&index) {
            // The head member renders the whole span group — its
            // siblings' slots are `span_member` no-ops.
            if index == SPAN_KEYS[0] {
                render_span_group(pad_buffer, pad, secs, z)?;
            }
            continue;
        }
        let mut key = PixelBuffer::new(Size::new(key_px, key_px));
        key_bg(&mut key, pad, index, z)?;
        scene(&mut key, pad, secs.as_secs_f64(), z)?;
        blit_key(pad_buffer, &key, index, z)?;
    }
    Ok(())
}

/// Blits one rendered key buffer onto its bezel rect in the sheet.
fn blit_key(pad_buffer: &mut PixelBuffer<BgraPremultiplied>, key: &PixelBuffer, index: usize, z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    let cell = key_rect(index).expect("index < capacity");
    let dest = Rect::new(
        Vec2::<Pixels>::new(cell.min.x * z.as_f64(), cell.min.y * z.as_f64()),
        Vec2::<Pixels>::new(cell.size.x * z.as_f64(), cell.size.y * z.as_f64()),
    );
    pad_buffer.draw_buffer(key, dest)?;
    Ok(())
}

/// Renders the span group — the head member produces one combined
/// buffer across `SPAN_SHAPE` keys, then each member's LCD shows its
/// `Grid::rect_within` slice. Hover/press tint lands on top of the
/// slice so members stay individually hit-able keys.
fn render_span_group(pad_buffer: &mut PixelBuffer<BgraPremultiplied>, pad: &Pad, secs: Duration, z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    let key_px = (KEY.as_f64() * z.as_f64()) as u32;
    let mut combined = PixelBuffer::new(Size::new(key_px * SPAN_SHAPE.cols(), key_px * SPAN_SHAPE.rows()));
    span::span_quadrant(&mut combined, pad, secs.as_secs_f64(), z)?;
    let frame = Rect::new(
        Vec2::<Pixels>::new(0.0, 0.0),
        Vec2::<Pixels>::new(f64::from(combined.width().0), f64::from(combined.height().0)),
    );
    for (member, &index) in SPAN_KEYS.iter().enumerate() {
        let mut key = PixelBuffer::new(Size::new(key_px, key_px));
        key_bg(&mut key, pad, index, z)?;
        if let Some(cell) = SPAN_SHAPE.cell(member as u32) {
            let slice = combined.cropped(SPAN_SHAPE.rect_within(cell, frame).to_i32_enclosing());
            key.draw_buffer(&slice, bounds(z))?;
        }
        if pad.pressed == Some(index) {
            key.fill_rect(FillRect::new(bounds(z), color(PadColor::KeyPressBg), Alpha::new(0.55)))?;
        } else if pad.hover == Some(index) {
            key.fill_rect(FillRect::new(bounds(z), color(PadColor::Hover), Alpha::new(0.08)))?;
        }
        blit_key(pad_buffer, &key, index, z)?;
    }
    Ok(())
}

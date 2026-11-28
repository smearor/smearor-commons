//! Headless sheet dump — `FONT_ICON_DUMP=/tmp font_icon_demo` writes
//! `font_icon_{raster,cairo}.png` into the given directory and exits,
//! mirroring `DEMO_DUMP` in `interactive_demo`.

use cairo::ImageSurface;
use smearor_commons_buffer::BgraPremultiplied;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::prelude::*;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_geometry::Size;
use std::error::Error;
use std::fs::File;
use std::path::Path;

use crate::sheet::Content;
use crate::sheet::render_sheet_cairo;
use crate::sheet::render_sheet_raster;
use crate::sheet::sheet_size;

/// Renders the contact sheet on both backends into `dir` —
/// `FONT_ICON_ZOOM` scales it like the toolbar slider.
pub fn dump_sheets(dir: &str) -> Result<(), Box<dyn Error>> {
    let z = std::env::var("FONT_ICON_ZOOM")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
        .map(ScaleFactor::new)
        .unwrap_or(ScaleFactor::ONE);
    let content = Content {
        text: "smearor",
        icon_name: "nf-fa-star",
        z,
    };
    let logical = sheet_size();
    let size = Size::new((f64::from(logical.x) * z.as_f64()).ceil() as u32, (f64::from(logical.y) * z.as_f64()).ceil() as u32);

    let mut buffer = PixelBuffer::<BgraPremultiplied>::new(size);
    render_sheet_raster(&mut buffer, &content).map_err(|e| format!("raster: {e}"))?;
    buffer.dump_png(Path::new(dir).join("font_icon_raster.png"))?;

    let surface = ImageSurface::create(cairo::Format::ARgb32, size.x as i32, size.y as i32)?;
    let context = cairo::Context::new(&surface)?;
    // The cairo path carries the zoom on the context — the scenes
    // inside render at `z = 1` (see `render_sheet_cairo`).
    context.scale(z.as_f64(), z.as_f64());
    {
        let mut target = CairoTarget::new(&context, logical);
        render_sheet_cairo(&mut target, &content).map_err(|e| format!("cairo: {e}"))?;
    }
    surface.write_to_png(&mut File::create(Path::new(dir).join("font_icon_cairo.png"))?)?;
    Ok(())
}

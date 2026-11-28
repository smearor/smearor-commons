//! Headless sheet dump — `FONT_ICON_DUMP=/tmp font_icon_demo` writes
//! `font_icon_{raster,cairo}.png` into the given directory and exits,
//! mirroring `DEMO_DUMP` in `interactive_demo`.

use cairo::ImageSurface;
use smearor_commons_buffer::BgraPremultiplied;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::prelude::*;
use smearor_commons_geometry::ScaleFactor;
use std::error::Error;
use std::fs::File;
use std::path::Path;

use crate::sheet::Content;
use crate::sheet::render_sheet_cairo;
use crate::sheet::render_sheet_raster;
use crate::sheet::sheet_size;

/// Renders the contact sheet on both backends into `dir`.
pub fn dump_sheets(dir: &str) -> Result<(), Box<dyn Error>> {
    let content = Content {
        text: "smearor",
        icon_name: "nf-fa-star",
        z: ScaleFactor::ONE,
    };
    let size = sheet_size();

    let mut buffer = PixelBuffer::<BgraPremultiplied>::new(size);
    render_sheet_raster(&mut buffer, &content).map_err(|e| format!("raster: {e}"))?;
    buffer.dump_png(Path::new(dir).join("font_icon_raster.png"))?;

    let surface = ImageSurface::create(cairo::Format::ARgb32, size.x as i32, size.y as i32)?;
    let context = cairo::Context::new(&surface)?;
    {
        let mut target = CairoTarget::new(&context, size);
        render_sheet_cairo(&mut target, &content).map_err(|e| format!("cairo: {e}"))?;
    }
    surface.write_to_png(&mut File::create(Path::new(dir).join("font_icon_cairo.png"))?)?;
    Ok(())
}

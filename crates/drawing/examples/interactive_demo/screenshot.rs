//! PNG export — renders the scene offscreen on either backend.

use cairo::Context;
use cairo::Format;
use cairo::ImageSurface;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_buffer::Rgba;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::image_surface_from_buffer;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_geometry::Size;
use std::time::Duration;

use crate::model::CANVAS;
use crate::model::Demo;
use crate::scene::scene;

/// Renders the scene at the current zoom — WYSIWYG with the live view:
/// raster goes through the same device-resolution path, cairo draws
/// its vector scene scaled into a `CANVAS * z` surface.
pub fn screenshot(demo: &Demo, secs: Duration, cairo_backend: bool, z: ScaleFactor) -> Option<Vec<u8>> {
    let device = Size::new((f64::from(CANVAS.x) * z.as_f64()) as u32, (f64::from(CANVAS.y) * z.as_f64()) as u32);
    if cairo_backend {
        let surface = ImageSurface::create(Format::ARgb32, device.x as i32, device.y as i32).ok()?;
        let ctx = Context::new(&surface).ok()?;
        ctx.scale(z.as_f64(), z.as_f64());
        let mut target = CairoTarget::new(&ctx, CANVAS);
        scene(&mut target, demo, secs, ScaleFactor::ONE, None).ok()?;
        let mut out = Vec::new();
        surface.write_to_png(&mut out).ok()?;
        Some(out)
    } else {
        let mut buffer = PixelBuffer::<Rgba>::new(device);
        scene(&mut buffer, demo, secs, z, None).ok()?;
        let surface = image_surface_from_buffer(&buffer).ok()?;
        let mut out = Vec::new();
        surface.write_to_png(&mut out).ok()?;
        Some(out)
    }
}

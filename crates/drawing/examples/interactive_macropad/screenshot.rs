//! PNG export — renders the pad offscreen at the current zoom,
//! WYSIWYG with the live raster view.

use smearor_commons_buffer::BgraPremultiplied;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_drawing::prelude::*;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_geometry::Size;

use std::error::Error;
use std::time::Duration;

use crate::layout::CANVAS;
use crate::model::Pad;
use crate::scene::render_pad;

/// The screenshot filename, written next to the binary's working dir.
const NAME: &str = "interactive_macropad.png";

/// Renders the pad at `CANVAS × z` and dumps the PNG — returns the
/// filename for the status line.
pub fn screenshot(pad: &Pad, secs: Duration, z: ScaleFactor) -> Result<&'static str, Box<dyn Error>> {
    let device = Size::new((f64::from(CANVAS.x) * z.as_f64()) as u32, (f64::from(CANVAS.y) * z.as_f64()) as u32);
    let mut buffer = PixelBuffer::<BgraPremultiplied>::new(device);
    render_pad(&mut buffer, pad, secs, z)?;
    buffer.dump_png(NAME)?;
    Ok(NAME)
}

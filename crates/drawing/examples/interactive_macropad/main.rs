//! Interactive MacroPad simulation — a 5×3 sheet of 72px keys
//! rendered with draw specs on the raster backend, with real pointer
//! interaction: keys press, toggle keys flip state, the mpris key
//! plays/pauses, the badge key clears its count, and the 2×2 span
//! group renders one combined `TileGrid` buffer sliced across four
//! member keys — each still individually clickable.
//!
//! Run with:
//! ```sh
//! cargo run --example interactive_macropad -p smearor-commons-drawing --features cairo
//! ```
//!
//! Headless frame dump: `MACROPAD_DUMP=/tmp/pad.png cargo run ...`

mod input;
mod layout;
mod model;
mod palette;
mod scene;
mod screenshot;
mod ui;

use miette::IntoDiagnostic;
use miette::Result;
use smearor_commons_buffer::BgraPremultiplied;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_drawing::prelude::*;
use smearor_commons_geometry::ScaleFactor;

use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;

use std::time::Duration;

use crate::layout::CANVAS;
use crate::model::Pad;
use crate::scene::render_pad;
use crate::ui::build_ui;

const APP_ID: &str = "io.smearor.commons_drawing.interactive_macropad";

fn main() -> Result<glib::ExitCode> {
    gtk4::init().into_diagnostic()?;
    adw::init().into_diagnostic()?;

    if let Ok(path) = std::env::var("MACROPAD_DUMP") {
        let mut buffer = PixelBuffer::<BgraPremultiplied>::new(CANVAS);
        render_pad(&mut buffer, &Pad::new(), Duration::from_secs(90), ScaleFactor::ONE).map_err(|e| miette::miette!("{e}"))?;
        buffer.dump_png(&path).into_diagnostic()?;
        println!("wrote {path}");
        return Ok(glib::ExitCode::SUCCESS);
    }

    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    Ok(app.run())
}

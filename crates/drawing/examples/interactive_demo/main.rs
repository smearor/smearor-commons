//! Interactive demo for smearor-commons-drawing.
//!
//! A live dashboard exercising the **whole** drawing vocabulary: the
//! widget specs respond to pointer input with real `ControlState`
//! transitions (hover/press via the spec `hit` helpers), indicators
//! animate on a GTK tick, and every frame renders on either backend —
//! `CairoTarget` drawing vector-direct into the GTK draw context, or a
//! raster `PixelBuffer` blitted through an `ImageSurface`. The toolbar
//! switches backends, scales the scene and caps the raster frame rate.
//!
//! Run with:
//! ```sh
//! cargo run --example interactive_demo -p smearor-commons-drawing --features cairo
//! ```
//!
//! Headless frame dump for verification:
//! `DEMO_DUMP=/tmp/frame.png [DEMO_ZOOM=2.0] cargo run ...`
//! (`.raster.png` suffix selects the raster backend).

mod input;
mod model;
mod scene;
mod screenshot;
mod ui;

use miette::IntoDiagnostic;
use miette::Result;
use nerd_fonts_rs::init;

use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::ScaleFactor;

use std::time::Duration;

use crate::model::Demo;
use crate::model::DemoColor;
use crate::model::Hit;
use crate::screenshot::screenshot;
use crate::ui::build_ui;

const APP_ID: &str = "io.smearor.commons_drawing.interactive_demo";

fn main() -> Result<glib::ExitCode> {
    gtk4::init().into_diagnostic()?;
    adw::init().into_diagnostic()?;
    init().into_diagnostic()?;

    if let Ok(path) = std::env::var("DEMO_DUMP") {
        let demo = Demo {
            slider: Fraction::new(0.62),
            dial: Fraction::new(0.45),
            toggle: Fraction::new(0.7),
            toggle_on: true,
            checked: Fraction::ONE,
            check_on: true,
            accent: DemoColor::Blue,
            pages: 2,
            status_on: true,
            hover: Some(Hit::Toggle),
            pressed: None,
        };
        let z = std::env::var("DEMO_ZOOM")
            .ok()
            .and_then(|v| v.parse().ok())
            .map(ScaleFactor::new)
            .unwrap_or(ScaleFactor::ONE);
        if let Some(png) = screenshot(&demo, Duration::from_secs_f64(1.25), !path.ends_with(".raster.png"), z) {
            let _ = std::fs::write(&path, &png);
        }
        return Ok(glib::ExitCode::SUCCESS);
    }

    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    Ok(app.run())
}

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
//!
//! Raster hot-loop benchmark (release build recommended):
//! `DEMO_BENCH=200 [DEMO_ZOOM=2.0] cargo run --release ...`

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
use smearor_commons_buffer::BgraPremultiplied;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_drawing::ViewSurface;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_geometry::Size;

use std::time::Duration;
use std::time::Instant;

use crate::model::CANVAS;
use crate::model::Demo;
use crate::model::DemoColor;
use crate::model::Hit;
use crate::scene::SceneInput;
use crate::scene::dump_stats;
use crate::scene::scene;
use crate::screenshot::screenshot;
use crate::ui::build_ui;

const APP_ID: &str = "io.smearor.commons_drawing.interactive_demo";

fn main() -> Result<glib::ExitCode> {
    gtk4::init().into_diagnostic()?;
    adw::init().into_diagnostic()?;
    init().into_diagnostic()?;

    // Raster hot-loop benchmark: `scene()` at device resolution without
    // the PNG/upload overhead — `DEMO_BENCH=<frames>` exits headless.
    if let Ok(count) = std::env::var("DEMO_BENCH") {
        let frames = count.parse::<u32>().unwrap_or(200);
        let z = demo_zoom();
        let device = Size::new((f64::from(CANVAS.x) * z.as_f64()) as u32, (f64::from(CANVAS.y) * z.as_f64()) as u32);
        let demo = sample_demo();
        let upload = std::env::var_os("DEMO_UPLOAD").is_some();
        // DEMO_FULL: render the whole canvas every frame (no damage
        // diff) — isolates full-render cost from the dirty steady state.
        let full = std::env::var_os("DEMO_FULL").is_some();
        let mut buffer = PixelBuffer::<BgraPremultiplied>::new(device);
        let mut upload_ns = 0u128;
        let mut prev: Option<SceneInput> = None;
        let start = Instant::now();
        for i in 0..frames {
            let secs = Duration::from_secs_f64(f64::from(i) / 60.0);
            let dirty = scene(&mut buffer, &demo, secs, z, if full { None } else { prev.as_ref() }).ok().flatten();
            prev = Some(SceneInput { demo, secs, z });
            // The live upload: a ViewSurface handle over the buffer's
            // own memory — no pixel conversion at all.
            if upload && dirty.is_some() {
                let t0 = Instant::now();
                let _ = ViewSurface::new(buffer.view_mut());
                upload_ns += t0.elapsed().as_nanos();
            }
        }
        if upload {
            let up = upload_ns as f64 / 1e6 / f64::from(frames);
            println!("view-surface upload: {up:.4} ms/frame");
        }
        let elapsed = start.elapsed();
        println!("{frames} raster frames in {elapsed:.3?} — {:.3} ms/frame", elapsed.as_secs_f64() * 1e3 / f64::from(frames));
        dump_stats();
        return Ok(glib::ExitCode::SUCCESS);
    }

    // Damage-diff verification: renders the same frame sequence on two
    // buffers — a fresh full render each frame (repainting a single
    // buffer accumulates translucent blend edges, so it is not a valid
    // reference) and one advancing through dirty-region clipping —
    // and reports divergent bytes. `DEMO_VERIFY=<frames>`.
    if let Ok(count) = std::env::var("DEMO_VERIFY") {
        let frames = count.parse::<u32>().unwrap_or(120);
        let z = demo_zoom();
        let device = Size::new((f64::from(CANVAS.x) * z.as_f64()) as u32, (f64::from(CANVAS.y) * z.as_f64()) as u32);
        let demo = sample_demo();
        let mut clipped = PixelBuffer::<BgraPremultiplied>::new(device);
        let mut prev: Option<SceneInput> = None;
        let mut divergent_frames = 0u32;
        for i in 0..frames {
            let secs = Duration::from_secs_f64(f64::from(i) / 60.0);
            let mut full = PixelBuffer::<BgraPremultiplied>::new(device);
            let _ = scene(&mut full, &demo, secs, z, None);
            let _ = scene(&mut clipped, &demo, secs, z, prev.as_ref());
            prev = Some(SceneInput { demo, secs, z });
            let mut diff = 0usize;
            let mut lo = (usize::MAX, usize::MAX);
            let mut hi = (0usize, 0usize);
            for (idx, (a, b)) in full.view().data().iter().zip(clipped.view().data().iter()).enumerate() {
                if a != b {
                    diff += 1;
                    let (px, py) = (idx / 4 % device.x as usize, idx / 4 / device.x as usize);
                    lo = (lo.0.min(px), lo.1.min(py));
                    hi = (hi.0.max(px), hi.1.max(py));
                }
            }
            if diff > 0 {
                divergent_frames += 1;
                if i < 4 {
                    println!("frame {i}: {diff} divergent bytes in x:{}..{} y:{}..{}", lo.0, hi.0, lo.1, hi.1);
                }
            }
        }
        println!("{frames} frames verified — {divergent_frames} with damage-diff divergence");
        return Ok(glib::ExitCode::SUCCESS);
    }

    if let Ok(path) = std::env::var("DEMO_DUMP") {
        if let Some(png) = screenshot(&sample_demo(), Duration::from_secs_f64(1.25), !path.ends_with(".raster.png"), demo_zoom()) {
            let _ = std::fs::write(&path, &png);
        }
        return Ok(glib::ExitCode::SUCCESS);
    }

    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    Ok(app.run())
}

/// The showcase state for headless runs — mid-animation values plus a
/// hovered toggle so every control variant renders.
fn sample_demo() -> Demo {
    Demo {
        slider: Fraction::new(0.62),
        dial: Fraction::new(0.45),
        fader: Fraction::new(0.65),
        drawbar: Fraction::new(0.5),
        wheel: Fraction::new(0.6),
        toggle: Fraction::new(0.7),
        toggle_on: true,
        checked: Fraction::ONE,
        check_on: true,
        accent: DemoColor::Blue,
        pages: 2,
        status_on: true,
        hover: Some(Hit::Toggle),
        pressed: None,
    }
}

/// `DEMO_ZOOM` device scale for headless runs — one like the live slider.
fn demo_zoom() -> ScaleFactor {
    std::env::var("DEMO_ZOOM")
        .ok()
        .and_then(|v| v.parse().ok())
        .map(ScaleFactor::new)
        .unwrap_or(ScaleFactor::ONE)
}

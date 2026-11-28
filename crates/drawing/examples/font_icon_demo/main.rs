//! Interactive GTK4/Adwaita playground for every `DrawTextOps` and
//! `DrawIconOps` capability — a contact sheet where each cell exercises
//! one variant, rendered live on either backend.
//!
//! The header bar switches raster/cairo, scales the sheet, and feeds
//! the text/icon-name cells interactively — a bogus icon name shows
//! the placeholder fallback in real time. The screenshot button writes
//! `font_icon_{raster,cairo}.png` of the current sheet.
//!
//! ```sh
//! cargo run --example font_icon_demo -p smearor-commons-drawing --features cairo,png
//! ```
//!
//! Headless sheet dump for verification (writes both PNGs, exits):
//! `FONT_ICON_DUMP=/tmp font_icon_demo`

mod dump;
mod sheet;
mod ui;

use gtk4::prelude::*;
use libadwaita as adw;
use miette::IntoDiagnostic;
use miette::Result;
use nerd_fonts_rs::fonts;
use nerd_fonts_rs::init;

fn main() -> Result<()> {
    // The render fonts work headless — `init()` additionally registers
    // them with GTK, so the dump path inits them on its own.
    if let Some(dir) = std::env::var("FONT_ICON_DUMP").ok().filter(|d| !d.is_empty()) {
        fonts::init(None);
        return dump::dump_sheets(&dir).map_err(|e| miette::miette!("{e}"));
    }

    gtk4::init().into_diagnostic()?;
    adw::init().into_diagnostic()?;
    init().into_diagnostic()?;

    let app = adw::Application::builder().application_id("ai.cognition.smearor.font-icon-demo").build();
    app.connect_activate(ui::build_ui);
    let _guard = app.run();
    Ok(())
}

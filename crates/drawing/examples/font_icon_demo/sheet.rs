//! The contact sheet — every `DrawTextOps`/`DrawIconOps` capability as
//! one cell per variant, parametrized by zoom and the interactive
//! state (toolbar text + icon-name entries feed the cells live).

use nerd_fonts_rs::NerdFonts;
use nerd_fonts_rs::fonts::label_font;
use nerd_fonts_rs::fonts::nerd_font;
use smearor_commons_buffer::BgraPremultiplied;
use smearor_commons_buffer::PixelBuffer;
use smearor_commons_buffer::Rgba;
use smearor_commons_color::Color;
use smearor_commons_drawing::CairoTarget;
use smearor_commons_drawing::Codepoint;
use smearor_commons_drawing::FillRect;
use smearor_commons_drawing::Icon;
use smearor_commons_drawing::IconGrid;
use smearor_commons_drawing::StrokeRect;
use smearor_commons_drawing::prelude::*;
use smearor_commons_geometry::Grid;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_geometry::Size;
use smearor_commons_geometry::Vec2;
use std::error::Error;

/// Cell edge length at `z = 1` — icons center in their cell, labels
/// anchor at the bottom, so a square cell shows both policies.
pub const CELL: u32 = 104;
/// Width of the left column carrying the row caption.
const LABEL_W: u32 = 96;
/// The caption band at each cell's top — scenes render in the region
/// below it so view-filling ops never overlap the label.
const CAPTION_H: u32 = 16;
/// Sheet background.
const BACKGROUND: Color<f64> = Color::<f64>::new(0.09, 0.10, 0.13);
/// Cell background — slightly lifted from the sheet.
const CELL_BG: Color<f64> = Color::<f64>::new(0.11, 0.12, 0.16);
/// Caption color for the small op name at each cell's top edge.
const CAPTION: Color<u8> = Color::<u8>::new(140, 148, 160);
/// Row caption color.
const ROW_CAPTION: Color<u8> = Color::<u8>::new(200, 205, 215);
/// Demo accent.
const ACCENT: Color<f64> = Color::<f64>::new(0.22, 0.52, 0.94);
/// Secondary accent.
const TEAL: Color<f64> = Color::<f64>::new(0.2, 0.8, 0.7);
/// Warm accent for color overrides.
const AMBER: Color<f64> = Color::<f64>::new(0.95, 0.7, 0.2);
/// Icon names used by the grid cells.
const GRID_ICONS_2X2: &[&str] = &["nf-fa-star", "nf-fa-heart", "nf-fa-gamepad", "nf-md-cog"];
const GRID_ICONS_3X3: &[&str] = &[
    "nf-fa-star",
    "nf-fa-heart",
    "nf-fa-gamepad",
    "nf-md-cog",
    "nf-fa-music",
    "nf-linux-tux",
    "nf-md-cube",
    "nf-md-battery",
    "nf-fa-play",
];

/// Interactive content the cells render — the toolbar entries write
/// `text`/`icon_name`, every scene reads them through here.
pub struct Content<'a> {
    /// The toolbar text — drawn by the text cells.
    pub text: &'a str,
    /// The toolbar icon name — resolved by `draw_icon`'s cell;
    /// unknown names show the placeholder fallback live.
    pub icon_name: &'a str,
    /// The zoom all cell geometry scales with.
    pub z: ScaleFactor,
}

/// Resolves a `nf-*` icon name to its codepoint.
fn resolve_codepoint(name: &str) -> Option<char> {
    NerdFonts::codepoint(name).map(|c| c.as_char())
}

type Scene<T> = (&'static str, fn(&mut T, &Content<'_>) -> Result<(), Box<dyn Error>>);

/// The op name at a cell's top edge — itself a `draw_text` exercise.
fn caption<T>(t: &mut T, c: &Content<'_>, text: &str) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let z = c.z.as_f64();
    t.draw_text(
        label_font(),
        Vec2::<Pixels, f32>::new((4.0 * z) as f32, (12.0 * z) as f32),
        text,
        Pixels::new((9.0 * z) as f32),
        CAPTION,
    )?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Text scenes — DrawTextOps variants, one per cell
// ---------------------------------------------------------------------------

fn scene_draw_text<T>(t: &mut T, c: &Content<'_>) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let z = c.z.as_f64();
    t.draw_text(label_font(), Vec2::new((6.0 * z) as f32, (34.0 * z) as f32), c.text, Pixels::new((18.0 * z) as f32), ACCENT)?;
    t.draw_text(label_font(), Vec2::new((6.0 * z) as f32, (56.0 * z) as f32), "and 11px", Pixels::new((11.0 * z) as f32), TEAL)?;
    t.draw_text(
        label_font(),
        Vec2::new((6.0 * z) as f32, (70.0 * z) as f32),
        "u8 colors too",
        Pixels::new((13.0 * z) as f32),
        AMBER,
    )?;
    Ok(())
}

fn scene_text_centered<T>(t: &mut T, c: &Content<'_>) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let z = c.z.as_f64();
    t.draw_text_centered(label_font(), c.text, Pixels::new((40.0 * z) as f32), Pixels::new((16.0 * z) as f32), ACCENT)?;
    t.draw_text_centered(label_font(), "runs", Pixels::new((62.0 * z) as f32), Pixels::new((12.0 * z) as f32), TEAL)?;
    Ok(())
}

fn scene_text_extent<T>(t: &mut T, c: &Content<'_>) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let z = c.z.as_f64();
    let extent = t.text_extent(label_font(), c.text, Pixels::new((14.0 * z) as f32))?;
    let origin = Vec2::<Pixels>::new(10.0 * z, 46.0 * z);
    t.stroke_rect(StrokeRect::new(
        Rect::new(origin - Vec2::<Pixels>::new(0.0, extent.y * 0.8), extent + Vec2::<Pixels>::new(4.0 * z, extent.y * 0.25)),
        TEAL,
        Pixels::new(z as f32),
        1.0,
    ))?;
    t.draw_text(
        label_font(),
        Vec2::<Pixels, f32>::new(origin.x as f32, origin.y as f32),
        c.text,
        Pixels::new((14.0 * z) as f32),
        ACCENT,
    )?;
    Ok(())
}

fn scene_bitmap_fallback<T>(t: &mut T, c: &Content<'_>) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let z = c.z.as_f64();
    // `None` font drops to the built-in bitmap renderer.
    t.draw_text(None, Vec2::new((6.0 * z) as f32, (48.0 * z) as f32), "no font", Pixels::new((14.0 * z) as f32), TEAL)?;
    Ok(())
}

fn scene_label<T>(t: &mut T, c: &Content<'_>) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    t.draw_label(label_font(), c.text, true, None)?;
    Ok(())
}

fn scene_label_truncated<T>(t: &mut T, _c: &Content<'_>) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    t.draw_label(label_font(), "a label far too wide for this cell no matter the zoom", true, None)?;
    Ok(())
}

fn scene_label_states<T>(t: &mut T, _c: &Content<'_>) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    t.draw_label(label_font(), "amber", true, Some(AMBER))?;
    Ok(())
}

fn scene_label_bitmap<T>(t: &mut T, _c: &Content<'_>) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    t.draw_label(None, "no font", true, None)?;
    Ok(())
}

fn scene_icons_in_text<T>(t: &mut T, c: &Content<'_>) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let z = c.z.as_f64();
    t.draw_text(
        nerd_font(),
        Vec2::new((10.0 * z) as f32, (62.0 * z) as f32),
        "\u{F11B} \u{E795} \u{F17C}",
        Pixels::new((24.0 * z) as f32),
        ACCENT,
    )?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Icon scenes — DrawIconOps variants, one per cell
// ---------------------------------------------------------------------------

fn scene_icon<T>(t: &mut T, c: &Content<'_>) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    // The toolbar icon name — resolving a bogus name falls back to the
    // placeholder, so type "nf-zzz" to watch the fallback live.
    t.draw_icon(Icon::new(nerd_font(), c.icon_name, true, &resolve_codepoint, Some(AMBER)))?;
    Ok(())
}

fn scene_icon_inactive<T>(t: &mut T, _c: &Content<'_>) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    t.draw_icon(Icon::new(nerd_font(), "nf-fa-heart", false, &resolve_codepoint, None))?;
    Ok(())
}

fn scene_icon_default<T>(t: &mut T, _c: &Content<'_>) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    t.draw_icon(Icon::new(nerd_font(), "nf-fa-gamepad", true, &resolve_codepoint, None))?;
    Ok(())
}

fn scene_icon_unknown<T>(t: &mut T, _c: &Content<'_>) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    // An unresolvable name falls back to the placeholder.
    t.draw_icon(Icon::new(nerd_font(), "nf-zzz-missing", true, &resolve_codepoint, None))?;
    Ok(())
}

fn scene_icon_no_font<T>(t: &mut T, _c: &Content<'_>) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    t.draw_icon(Icon::new(None, "nf-fa-star", true, &resolve_codepoint, None))?;
    Ok(())
}

fn scene_placeholder<T>(t: &mut T, _c: &Content<'_>) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    t.draw_icon_placeholder(true, Some(TEAL))?;
    Ok(())
}

fn scene_codepoint<T>(t: &mut T, c: &Content<'_>) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let z = c.z.as_f64();
    if let Some(font) = nerd_font() {
        t.draw_codepoint(Codepoint::new(
            font,
            '\u{F11B}',
            Vec2::<Pixels, f32>::new((f64::from(CELL) * z / 2.0 - 10.0 * z) as f32, (44.0 * z) as f32),
            Pixels::new((34.0 * z) as f32),
            ACCENT,
        ))?;
        t.draw_codepoint(Codepoint::new(
            font,
            '\u{E795}',
            Vec2::<Pixels, f32>::new((f64::from(CELL) * z - 26.0 * z) as f32, (64.0 * z) as f32),
            Pixels::new((18.0 * z) as f32),
            TEAL,
        ))?;
    }
    Ok(())
}

fn scene_grid_2x2<T>(t: &mut T, _c: &Content<'_>) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    if let Some(font) = nerd_font() {
        t.draw_icon_grid(IconGrid::new(font, GRID_ICONS_2X2, Grid::for_items(4, 2), true, &resolve_codepoint))?;
    }
    Ok(())
}

fn scene_grid_3x3<T>(t: &mut T, _c: &Content<'_>) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    if let Some(font) = nerd_font() {
        t.draw_icon_grid(IconGrid::new(font, GRID_ICONS_3X3, Grid::for_items(9, 3), true, &resolve_codepoint))?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Sheet assembly — same scene list on both backends
// ---------------------------------------------------------------------------

fn text_scenes<T>() -> Vec<Scene<T>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    vec![
        ("draw_text", scene_draw_text::<T>),
        ("text_centered", scene_text_centered::<T>),
        ("text_extent", scene_text_extent::<T>),
        ("bitmap fallback", scene_bitmap_fallback::<T>),
        ("draw_label", scene_label::<T>),
        ("label trunc.", scene_label_truncated::<T>),
        ("label states", scene_label_states::<T>),
        ("label bitmap", scene_label_bitmap::<T>),
        ("icons in text", scene_icons_in_text::<T>),
    ]
}

fn icon_scenes<T>() -> Vec<Scene<T>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    vec![
        ("draw_icon", scene_icon::<T>),
        ("icon inactive", scene_icon_inactive::<T>),
        ("icon default", scene_icon_default::<T>),
        ("icon unknown", scene_icon_unknown::<T>),
        ("icon no font", scene_icon_no_font::<T>),
        ("placeholder", scene_placeholder::<T>),
        ("codepoint", scene_codepoint::<T>),
        ("grid 2x2", scene_grid_2x2::<T>),
        ("grid 3x3", scene_grid_3x3::<T>),
    ]
}

/// Sheet size at `z = 1` — `ui` fits it into the drawing area.
pub fn sheet_size() -> Size<u32> {
    let columns = icon_scenes::<PixelBuffer<Rgba>>().len().max(text_scenes::<PixelBuffer<Rgba>>().len()) as u32;
    Size::new(LABEL_W + columns * CELL, CELL * 2 + 8)
}

/// A cell's rect inside the (unscaled) sheet — column 0 is the caption.
fn cell_rect(col: u32, row: u32) -> Rect<Pixels> {
    Rect::new(
        Vec2::<Pixels>::new((LABEL_W + col * CELL) as f64, (4 + row * CELL) as f64),
        Vec2::<Pixels>::new(f64::from(CELL), f64::from(CELL)),
    )
}

/// Renders the row captions into the label column.
fn row_captions<T>(t: &mut T, z: ScaleFactor) -> Result<(), Box<dyn Error>>
where
    T: DrawOps,
    T::Error: Error + 'static,
{
    let zf = z.as_f64();
    for (row, text) in ["text ops", "icon ops"].iter().enumerate() {
        let y = (4 + row as u32 * CELL + CELL / 2) as f64 * zf;
        t.draw_text(
            label_font(),
            Vec2::<Pixels, f32>::new((8.0 * zf) as f32, y as f32),
            text,
            Pixels::new((13.0 * zf) as f32),
            ROW_CAPTION,
        )?;
    }
    Ok(())
}

/// Renders the whole sheet into `buffer` (sized `sheet_size() * z`):
/// each cell rasterizes into its own `Rgba` tile and blits in —
/// exercising `draw_buffer` as the compositing step.
pub fn render_sheet_raster(buffer: &mut PixelBuffer<BgraPremultiplied>, content: &Content<'_>) -> Result<(), Box<dyn Error>> {
    let z = content.z;
    buffer.fill_background(BACKGROUND)?;
    row_captions(buffer, z)?;

    let zf = z.as_f64();
    let cell_px = (f64::from(CELL) * zf).ceil() as u32;
    let band_px = (f64::from(CAPTION_H) * zf).ceil() as u32;
    let tile_px = cell_px - band_px;
    for (row, scenes) in [text_scenes::<PixelBuffer<Rgba>>(), icon_scenes::<PixelBuffer<Rgba>>()].into_iter().enumerate() {
        for (col, (name, scene)) in scenes.iter().enumerate() {
            let mut cell = PixelBuffer::<Rgba>::new(Size::new(cell_px, cell_px));
            cell.fill_background(CELL_BG)?;
            caption(&mut cell, content, name)?;

            // Scenes render below the caption band — view-filling ops
            // (icons, grids) would otherwise overlap the label.
            let mut tile = PixelBuffer::<Rgba>::new(Size::new(cell_px, tile_px));
            tile.fill_background(CELL_BG)?;
            scene(&mut tile, content).map_err(|e| std::boxed::Box::<dyn Error>::from(format!("cell {col}: {e}")))?;
            cell.view_mut().draw_buffer(
                &tile,
                Rect::new(Vec2::<Pixels>::new(0.0, f64::from(band_px)), Vec2::<Pixels>::new(f64::from(cell_px), f64::from(tile_px))),
            )?;

            let rect = cell_rect(col as u32, row as u32);
            let dest = Rect::new(rect.min * zf, rect.size * zf);
            buffer.view_mut().draw_buffer(&cell, dest)?;
        }
    }
    Ok(())
}

/// Renders the whole sheet through cairo: the caller has already
/// applied zoom via `ctx.scale`, so cells draw at unscaled size under
/// a translated `CairoTarget` — the same cell path the raster tiles
/// take, but vector-direct.
pub fn render_sheet_cairo(target: &mut CairoTarget, content: &Content<'_>) -> Result<(), Box<dyn Error>> {
    // The cairo path carries the zoom on the context — scenes must
    // render at `z = 1` or their positions would scale twice.
    let unscaled = Content {
        text: content.text,
        icon_name: content.icon_name,
        z: ScaleFactor::ONE,
    };
    target.fill_background(BACKGROUND)?;
    row_captions(target, ScaleFactor::ONE)?;

    let ctx = target.context();
    for (row, scenes) in [text_scenes::<CairoTarget>(), icon_scenes::<CairoTarget>()].into_iter().enumerate() {
        for (col, (name, scene)) in scenes.iter().enumerate() {
            let rect = cell_rect(col as u32, row as u32);
            ctx.save()?;
            ctx.translate(rect.min.x, rect.min.y);
            let mut cell = CairoTarget::new(ctx, Size::new(CELL, CELL));
            // `fill_rect` on the cell rect — `fill_background` would
            // paint the whole sheet surface, erasing prior cells.
            cell.fill_rect(FillRect::new(
                Rect::new(Vec2::<Pixels>::new(0.0, 0.0), Vec2::<Pixels>::new(f64::from(CELL), f64::from(CELL))),
                CELL_BG,
                1.0,
            ))?;
            caption(&mut cell, &unscaled, name)?;

            ctx.translate(0.0, f64::from(CAPTION_H));
            let mut tile = CairoTarget::new(ctx, Size::new(CELL, CELL - CAPTION_H));
            scene(&mut tile, &unscaled).map_err(|e| std::boxed::Box::<dyn Error>::from(format!("cell {col}: {e}")))?;
            ctx.restore()?;
        }
    }
    Ok(())
}

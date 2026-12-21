//! Span-group scenes — the head member renders one combined buffer
//! over the whole 2×2 key area and `render_pad` slices it onto each
//! member's LCD, mirroring the launcher's `span_group` pipeline.

use smearor_commons_buffer::PixelBuffer;
use smearor_commons_drawing::TileCell;
use smearor_commons_drawing::TileGrid;
use smearor_commons_drawing::TileText;
use smearor_commons_drawing::prelude::*;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;
use smearor_commons_geometry::ScaleFactor;
use smearor_commons_geometry::SpanGrid;
use smearor_commons_geometry::Vec2;

use std::error::Error;

use crate::layout::KEY;
use crate::layout::SPAN_SHAPE;
use crate::model::Pad;
use crate::palette::PadColor;
use crate::palette::color;
use crate::palette::label;
use crate::palette::tile_icon;

/// A member key's slot — its pixels arrive sliced from the head
/// member's combined buffer, so the per-key scene is empty.
pub fn span_member(_k: &mut PixelBuffer, _p: &Pad, _secs: f64, _z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    Ok(())
}

/// The combined buffer's bounds — `SPAN_SHAPE` keys wide and tall.
pub fn span_bounds(z: ScaleFactor) -> Rect<Pixels> {
    let edge = KEY.as_f64() * z.as_f64();
    Rect::new(
        Vec2::<Pixels>::new(0.0, 0.0),
        Vec2::<Pixels>::new(edge * f64::from(SPAN_SHAPE.cols()), edge * f64::from(SPAN_SHAPE.rows())),
    )
}

/// The head member's scene — one `TileGrid` spanning all member keys.
/// `SpanGrid::cells_of_key` maps the selected member back onto the
/// cell it owns, so render and hit-test share the same layout object.
pub fn span_quadrant(k: &mut PixelBuffer, p: &Pad, _secs: f64, z: ScaleFactor) -> Result<(), Box<dyn Error>> {
    const APPS: [(&str, &str); 4] = [
        ("nf-fa-terminal", "term"),
        ("nf-fa-firefox", "web"),
        ("nf-fa-folder", "files"),
        ("nf-fa-envelope", "mail"),
    ];
    let layout = SpanGrid::per_key(SPAN_SHAPE);
    let selected_cell = p
        .span_selected
        .and_then(|m| SPAN_SHAPE.cell(m))
        .and_then(|key| layout.cells_of_key(key).next())
        .and_then(|cell| layout.cell_grid().index(cell));
    let cells: Vec<TileCell> = APPS
        .iter()
        .enumerate()
        .map(|(i, (name, label_text))| {
            let selected = selected_cell == Some(i as u32);
            TileCell::Stack {
                icon: tile_icon(name, selected),
                text: TileText::new(label_text, if selected { color(PadColor::Accent) } else { color(PadColor::Dim) }).with_font(label()),
            }
        })
        .collect();
    k.draw_tile_grid(TileGrid::new(span_bounds(z), layout.cell_grid()).with_cells(&cells))?;
    Ok(())
}

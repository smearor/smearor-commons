//! The [`StatusTile`] draw spec — the icon-over-text button tile.

use crate::ops::TileIcon;
use crate::ops::TileLayout;
use crate::ops::TileLines;
use crate::ops::TileText;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;

/// Default vertical anchor of the icon slot, as a fraction of the
/// tile height.
pub const STATUS_TILE_ICON_ANCHOR: Fraction = Fraction::new(0.35);
/// Default baseline anchor of the main line, as a fraction of the
/// tile height.
pub const STATUS_TILE_MAIN_ANCHOR: Fraction = Fraction::new(0.72);
/// Default baseline anchor of the info line, as a fraction of the
/// tile height.
pub const STATUS_TILE_INFO_ANCHOR: Fraction = Fraction::new(0.92);
/// Icon cap — `min(w, h) * 0.5` capped at this many pixels.
pub const STATUS_TILE_ICON_MAX: f32 = 40.0;

/// A status tile's draw specification: an optional icon slot over one
/// to four text lines — the shared "button face" idiom of status
/// widgets.
///
/// The vertical layout follows [`TileLines::len`] — see
/// [`TileLayout`] for the anchor and size defaults per line count.
#[derive(Clone, Copy)]
pub struct StatusTile<'a> {
    /// Tile area, typically the full button.
    pub bounds: Rect<Pixels>,
    /// Active-state flag for the icon's default color policy.
    pub is_active: bool,
    /// Icon slot — centered horizontally at its anchor.
    pub icon: Option<TileIcon<'a>>,
    /// Text lines, top to bottom.
    pub lines: TileLines<'a>,
}

impl<'a> StatusTile<'a> {
    /// Creates a tile on `bounds`; slots attach via `with_*`.
    pub fn new(bounds: Rect<Pixels>) -> Self {
        Self {
            bounds,
            is_active: false,
            icon: None,
            lines: TileLines::new(),
        }
    }

    /// Sets the active-state flag.
    pub fn with_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    /// Sets the icon slot.
    pub fn with_icon(mut self, icon: TileIcon<'a>) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Appends a text line.
    pub fn with_line(mut self, line: TileText<'a>) -> Self {
        self.lines.push(line);
        self
    }

    /// Appends text lines, top to bottom.
    pub fn with_lines(mut self, lines: impl IntoIterator<Item = TileText<'a>>) -> Self {
        for line in lines {
            self.lines.push(line);
        }
        self
    }

    /// The vertical layout implied by the pushed line count.
    pub fn layout(&self) -> TileLayout {
        TileLayout::from_line_count(self.lines.len())
    }

    /// The icon slot's resolved size.
    pub fn icon_size(&self) -> Pixels<f32> {
        let (w, h) = (self.bounds.size.x as f32, self.bounds.size.y as f32);
        self.icon
            .and_then(|i| i.size)
            .unwrap_or_else(|| Pixels::new((w.min(h) * 0.5).min(STATUS_TILE_ICON_MAX)))
    }

    /// The icon slot's resolved center anchor — its override, else
    /// the layout's default for the current line count.
    pub fn icon_anchor(&self) -> Fraction {
        self.icon.and_then(|i| i.anchor).unwrap_or_else(|| self.layout().icon_anchor(self.lines.len()))
    }

    /// A line's resolved baseline anchor: its override, else the
    /// layout table entry for `index`.
    pub fn line_anchor(&self, index: usize) -> Fraction {
        let layout = self.layout();
        self.lines
            .get(index)
            .and_then(|l| l.anchor)
            .unwrap_or_else(|| layout.line_anchors(self.icon.is_some()).get(index).copied().unwrap_or(STATUS_TILE_INFO_ANCHOR))
    }

    /// A line's resolved font size: its override, else the layout's
    /// [`crate::ops::FontScale`] resolved against the tile height.
    pub fn line_size(&self, index: usize) -> Pixels<f32> {
        let h = Pixels::new(self.bounds.size.y as f32);
        self.lines
            .get(index)
            .and_then(|l| l.size)
            .unwrap_or_else(|| self.layout().line_scale(index).resolve(h))
    }
}

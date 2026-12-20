//! The [`TileGrid`] draw spec — an N×M grid of cell contents.

use crate::ops::FontScale;
use crate::ops::TileCell;
use smearor_commons_geometry::Cell;
use smearor_commons_geometry::Fraction;
use smearor_commons_geometry::Grid;
use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Rect;

/// Icon fill of an `Icon` cell — `min(w, h)` of the cell times this.
pub const TILE_GRID_ICON_FILL: f32 = 0.6;
/// Text baseline anchor inside a `Text` cell.
pub const TILE_GRID_TEXT_ANCHOR: Fraction = Fraction::new(0.62);
/// Text size rule of a `Text` cell, resolved against cell height.
pub const TILE_GRID_TEXT_SCALE: FontScale = FontScale::new(0.42, 8.0, 24.0);
/// Icon center anchor inside a `Stack` cell.
pub const TILE_GRID_STACK_ICON_ANCHOR: Fraction = Fraction::new(0.30);
/// Icon fill inside a `Stack` cell.
pub const TILE_GRID_STACK_ICON_FILL: f32 = 0.45;
/// Text baseline anchor inside a `Stack` cell.
pub const TILE_GRID_STACK_TEXT_ANCHOR: Fraction = Fraction::new(0.92);
/// Text size rule of a `Stack` cell's label.
pub const TILE_GRID_STACK_TEXT_SCALE: FontScale = FontScale::new(0.26, 6.0, 12.0);

/// An N×M grid tile: `bounds` partitioned by `grid`, each cell
/// holding a [`TileCell`] — the two-dimensional counterpart of the
/// one-dimensional [`crate::ops::StatusTile`] line stack.
///
/// `cells` are addressed row-major: index `i` maps to
/// [`Grid::cell`]`(i)`; indexes past [`Grid::capacity`] are ignored.
#[derive(Clone, Copy)]
pub struct TileGrid<'a> {
    /// Tile area, typically the full button.
    pub bounds: Rect<Pixels>,
    /// Active-state flag for the icon slots' default color policy.
    pub is_active: bool,
    /// The N×M partition of `bounds`.
    pub grid: Grid,
    /// Cell contents in row-major order; extra cells are ignored and
    /// uncovered cells stay empty.
    pub cells: &'a [TileCell<'a>],
}

impl<'a> TileGrid<'a> {
    /// Creates a grid tile on `bounds` partitioned by `grid`; cells
    /// attach via [`with_cells`](Self::with_cells).
    pub fn new(bounds: Rect<Pixels>, grid: Grid) -> Self {
        Self {
            bounds,
            is_active: false,
            grid,
            cells: &[],
        }
    }

    /// Sets the active-state flag.
    pub fn with_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    /// Sets the cell contents, row-major.
    pub fn with_cells(mut self, cells: &'a [TileCell<'a>]) -> Self {
        self.cells = cells;
        self
    }

    /// The [`Rect`] of the cell at row-major `index`, or `None` past
    /// [`Grid::capacity`].
    ///
    /// Edges of adjacent cells are bit-identical — the partition
    /// anchors each edge at `bounds.min` independently.
    pub fn cell_rect(&self, index: u32) -> Option<Rect<Pixels>> {
        self.grid.cell(index).map(|cell| self.grid.rect_within(cell, self.bounds))
    }

    /// The [`Rect`] of `cell` — for consumers that already hold a
    /// [`Cell`], e.g. hit-testing backwards through [`Grid::index`].
    pub fn rect_of(&self, cell: Cell) -> Rect<Pixels> {
        self.grid.rect_within(cell, self.bounds)
    }
}

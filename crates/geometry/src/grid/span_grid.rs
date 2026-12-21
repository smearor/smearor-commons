//! A logical cell grid aligned to a physical key grid.
//!
//! ```
//! use smearor_commons_geometry::{Cell, Col, Grid, Row, SpanGrid};
//!
//! // Six content cells over a 2×2 physical span: two cell rows per key.
//! let layout = SpanGrid::for_items(Grid::new(2, 2), 6);
//! assert_eq!(layout.cell_grid(), Grid::new(2, 4));
//! assert!(layout.is_key_aligned());
//! assert_eq!(layout.key_of_index(5), Some(Cell::new(Col(1), Row(1))));
//! ```

use crate::Cell;
use crate::Col;
use crate::Grid;
use crate::QuarterTurn;
use crate::Row;

/// Maps a logical [`cell_grid`](Self::cell_grid) of content cells onto a
/// physical [`key_grid`](Self::key_grid) of buttons.
///
/// The mapping invariant is per-axis alignment — on each axis the cell
/// count is a multiple of the key count (cells subdivide keys) or a
/// divisor of it (cells merge keys) — so every cell boundary coincides
/// with a key boundary. A compositor slicing the combined raster at key
/// edges then never cuts through a cell.
///
/// The same object answers both directions of the mapping: renderers
/// ask [`key_of_cell`](Self::key_of_cell), input handlers ask
/// [`cells_of_key`](Self::cells_of_key).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpanGrid {
    key_grid: Grid,
    cell_grid: Grid,
}

impl SpanGrid {
    /// Pairs `key_grid` with `cell_grid` — `Some` only when every cell
    /// boundary lands on a key boundary ([`is_key_aligned`](Self::is_key_aligned)).
    pub fn new(key_grid: Grid, cell_grid: Grid) -> Option<Self> {
        let layout = Self { key_grid, cell_grid };
        layout.is_key_aligned().then_some(layout)
    }

    /// One content cell per key — the cell grid equals the key grid.
    pub fn per_key(key_grid: Grid) -> Self {
        Self { key_grid, cell_grid: key_grid }
    }

    /// `item_count` cells in row-major order over the key grid.
    ///
    /// Cell columns equal key columns; cell rows are `item_count`
    /// divided by the column count rounded up to a multiple of key
    /// rows, so every key hosts the same whole number of cell rows.
    /// `item_count` below capacity still fills the span: four cells
    /// on a 2×2 span are [`per_key`](Self::per_key).
    pub fn for_items(key_grid: Grid, item_count: u32) -> Self {
        let cols = key_grid.cols();
        let rows = item_count.div_ceil(cols).max(1).div_ceil(key_grid.rows()) * key_grid.rows();
        Self {
            key_grid,
            cell_grid: Grid::new(cols, rows),
        }
    }

    /// Cells spanning multiple keys — `Some` only when `cell_grid`
    /// dimensions divide the key grid dimensions on both axes.
    pub fn merged(key_grid: Grid, cell_grid: Grid) -> Option<Self> {
        (key_grid.cols().is_multiple_of(cell_grid.cols()) && key_grid.rows().is_multiple_of(cell_grid.rows())).then_some(Self { key_grid, cell_grid })
    }

    /// `true` when every cell boundary coincides with a key boundary —
    /// per axis, the cell count is a multiple or a divisor of the key
    /// count. Always holds for the constructors; [`new`](Self::new)
    /// rejects unaligned pairs.
    pub fn is_key_aligned(&self) -> bool {
        axis_aligned(self.cell_grid.cols(), self.key_grid.cols()) && axis_aligned(self.cell_grid.rows(), self.key_grid.rows())
    }

    /// The physical key grid — the span's button layout.
    pub const fn key_grid(&self) -> Grid {
        self.key_grid
    }

    /// The logical content grid — partition of the same bounds.
    pub const fn cell_grid(&self) -> Grid {
        self.cell_grid
    }

    /// Cells overlapping a single key per axis — `1` on axes where
    /// merged cells cover multiple keys.
    pub fn cells_per_key(&self) -> Grid {
        Grid::new((self.cell_grid.cols() / self.key_grid.cols()).max(1), (self.cell_grid.rows() / self.key_grid.rows()).max(1))
    }

    /// The key containing `cell` — for subdividing axes the cell's
    /// owning key, for merging axes the cell's first key.
    pub fn key_of_cell(&self, cell: Cell) -> Cell {
        Cell::new(
            Col(cell.col.0 * self.key_grid.cols() / self.cell_grid.cols()),
            Row(cell.row.0 * self.key_grid.rows() / self.cell_grid.rows()),
        )
    }

    /// [`key_of_cell`](Self::key_of_cell) by linear cell-grid index.
    pub fn key_of_index(&self, cell_index: u32) -> Option<Cell> {
        self.cell_grid.cell(cell_index).map(|cell| self.key_of_cell(cell))
    }

    /// The cells overlapping `key`, row-major — the inverse direction
    /// of [`key_of_cell`](Self::key_of_cell), for hit-testing and
    /// per-key dispatch.
    pub fn cells_of_key(&self, key: Cell) -> impl Iterator<Item = Cell> + '_ {
        let col_start = key.col.0 * self.cell_grid.cols() / self.key_grid.cols();
        let col_end = ((key.col.0 + 1) * self.cell_grid.cols()).div_ceil(self.key_grid.cols());
        let row_start = key.row.0 * self.cell_grid.rows() / self.key_grid.rows();
        let row_end = ((key.row.0 + 1) * self.cell_grid.rows()).div_ceil(self.key_grid.rows());
        (row_start..row_end).flat_map(move |row| (col_start..col_end).map(move |col| Cell::new(Col(col), Row(row))))
    }

    /// Both grids rotated by `turn` — quarter turns transpose the
    /// mapping and preserve alignment.
    pub fn rotated(&self, turn: QuarterTurn) -> Self {
        Self {
            key_grid: self.key_grid.rotated(turn),
            cell_grid: self.cell_grid.rotated(turn),
        }
    }
}

/// Per-axis alignment: `cell` is a multiple or a divisor of `key`.
const fn axis_aligned(cell: u32, key: u32) -> bool {
    cell.is_multiple_of(key) || key.is_multiple_of(cell)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn per_key_maps_cells_onto_keys_one_to_one() {
        let layout = SpanGrid::per_key(Grid::new(2, 2));
        assert_eq!(layout.cell_grid(), Grid::new(2, 2));
        assert_eq!(layout.cells_per_key(), Grid::new(1, 1));
        for index in 0..4 {
            assert_eq!(layout.key_of_index(index), layout.cell_grid().cell(index));
        }
    }

    #[test]
    fn for_items_rounds_rows_up_to_key_row_multiples() {
        // Six cells on a 2×2 span need four rows — two per key, not
        // three ragged rows cutting the middle bezel.
        let layout = SpanGrid::for_items(Grid::new(2, 2), 6);
        assert_eq!(layout.cell_grid(), Grid::new(2, 4));
        assert_eq!(layout.cells_per_key(), Grid::new(1, 2));
        assert!(layout.is_key_aligned());
    }

    #[test]
    fn for_items_below_capacity_stays_per_key() {
        let layout = SpanGrid::for_items(Grid::new(2, 2), 4);
        assert_eq!(layout.cell_grid(), Grid::new(2, 2));
    }

    #[test]
    fn merged_cells_span_keys() {
        let layout = SpanGrid::merged(Grid::new(4, 2), Grid::new(2, 1)).expect("2×1 cells divide 4×2 keys");
        assert_eq!(layout.key_of_cell(Cell::new(Col(0), Row(0))), Cell::new(Col(0), Row(0)));
        // One merged cell covers keys 0–1; both report it.
        let cells: Vec<Cell> = layout.cells_of_key(Cell::new(Col(1), Row(0))).collect();
        assert_eq!(cells, vec![Cell::new(Col(0), Row(0))]);
    }

    #[test]
    fn merged_rejects_non_divisible_dims() {
        assert_eq!(SpanGrid::merged(Grid::new(3, 2), Grid::new(2, 2)), None);
    }

    #[test]
    fn new_rejects_unaligned_pairs() {
        // Three cell rows on two key rows: the ⅓-boundary sits mid-key.
        assert_eq!(SpanGrid::new(Grid::new(2, 2), Grid::new(2, 3)), None);
    }

    #[test]
    fn key_of_cell_and_cells_of_key_are_inverse() {
        let layout = SpanGrid::for_items(Grid::new(2, 2), 6); // 2×4 cells on 2×2 keys
        for index in 0..6 {
            let cell = layout.cell_grid().cell(index).expect("in range");
            let key = layout.key_of_cell(cell);
            assert!(layout.cells_of_key(key).any(|candidate| candidate == cell));
        }
    }

    #[test]
    fn cells_of_key_cover_whole_cell_grid() {
        let layout = SpanGrid::for_items(Grid::new(2, 2), 6);
        let mut cells: Vec<Cell> = (0..4).flat_map(|k| layout.cells_of_key(layout.key_grid().cell(k).unwrap())).collect();
        cells.sort_by_key(|cell| layout.cell_grid().index(*cell));
        assert_eq!(cells.len(), 8, "six filled + two empty cells");
    }

    #[test]
    fn rotated_preserves_alignment() {
        let layout = SpanGrid::for_items(Grid::new(2, 2), 6).rotated(QuarterTurn::Deg90);
        assert_eq!(layout.key_grid(), Grid::new(2, 2));
        assert_eq!(layout.cell_grid(), Grid::new(4, 2));
        assert!(layout.is_key_aligned());
    }
}

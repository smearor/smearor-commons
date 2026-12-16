//! A regular grid partitioning of a rectangular extent.
//!
//! ```
//! use smearor_commons_geometry::{Cell, Col, Grid, Rect, Row, Vec2};
//!
//! let grid = Grid::for_items(9, 4); // 4 cols, 3 rows
//! let cell = grid.cell(5).expect("in range");
//! assert_eq!(cell, Cell::new(Col(1), Row(1)));
//!
//! let extent = Vec2::<(), u32>::new(800, 600);
//! assert_eq!(grid.rect(cell, extent), Rect::new(Vec2::new(200, 200), Vec2::new(200, 200)));
//! ```

use crate::Cell;
use crate::Col;
use crate::Partition;
use crate::Polygon;
use crate::QuarterTurn;
use crate::Rect;
use crate::Row;
use crate::Vec2;
use serde::Deserialize;
use serde::Serialize;
use std::ops::Add;
use std::ops::Div;
use std::ops::Mul;
use std::ops::Sub;

/// A regular grid of `cols` × `rows` equal-sized cells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
pub struct Grid {
    cols: u32,
    rows: u32,
}

impl Grid {
    /// A grid of `cols` columns and `rows` rows.
    ///
    /// `0` clamps to `1`: an empty grid partitions nothing and would only
    /// surface as division by zero downstream.
    pub const fn new(cols: u32, rows: u32) -> Self {
        Self {
            cols: if cols == 0 { 1 } else { cols },
            rows: if rows == 0 { 1 } else { rows },
        }
    }

    /// A grid of `cols` columns with just enough rows to hold
    /// `item_count` items in row-major order.
    ///
    /// `0` items still yields one row: the grid describes a partition,
    /// not the items.
    pub fn for_items(item_count: u32, cols: u32) -> Self {
        let cols = cols.max(1);
        Self::new(cols, item_count.div_ceil(cols).max(1))
    }

    /// Number of columns.
    pub const fn cols(&self) -> u32 {
        self.cols
    }

    /// Number of rows.
    pub const fn rows(&self) -> u32 {
        self.rows
    }

    /// Total number of cells.
    pub const fn capacity(&self) -> u32 {
        self.cols * self.rows
    }

    /// The [`Cell`] at linear `index` in row-major order, or `None`
    /// when `index` exceeds [`capacity`](Self::capacity).
    pub fn cell(&self, index: u32) -> Option<Cell> {
        (index < self.capacity()).then(|| Cell::new(Col(index % self.cols), Row(index / self.cols)))
    }

    /// The linear row-major index of `cell`, or `None` when `cell`
    /// addresses outside this grid.
    pub fn index(&self, cell: Cell) -> Option<u32> {
        (cell.col.0 < self.cols && cell.row.0 < self.rows).then(|| cell.row.0 * self.cols + cell.col.0)
    }

    /// The grid rotated by `turn`. Quarter turns transpose the
    /// partition: `Grid::new(4, 3).rotated(Deg90)` is 3 × 4.
    pub fn rotated(&self, turn: QuarterTurn) -> Self {
        match turn {
            QuarterTurn::Deg0 | QuarterTurn::Deg180 => *self,
            QuarterTurn::Deg90 | QuarterTurn::Deg270 => Self::new(self.rows, self.cols),
        }
    }

    /// The cell rotated by `turn` — shorthand for
    /// `cell.rotated(turn, self)`.
    pub fn rotate_cell(&self, turn: QuarterTurn, cell: Cell) -> Cell {
        cell.rotated(turn, self)
    }

    /// The extent of a single cell when `extent` is partitioned by this
    /// grid. Integer extents keep the remainder unassigned at the
    /// right/bottom edge.
    pub fn cell_size<U, T>(&self, extent: Vec2<U, T>) -> Vec2<U, T>
    where
        T: Copy + Div<Output = T> + From<u32>,
    {
        Vec2::new(extent.x / T::from(self.cols), extent.y / T::from(self.rows))
    }

    /// The [`Rect`] of `cell` inside `extent`, with the partition
    /// anchored at the origin — shorthand for
    /// `rect_within(cell, Rect::new(origin, extent))`.
    pub fn rect<U, T>(&self, cell: Cell, extent: Vec2<U, T>) -> Rect<U, T>
    where
        T: Copy + Default + Add<Output = T> + Sub<Output = T> + Div<Output = T> + Mul<Output = T> + From<u32>,
    {
        self.rect_within(cell, Rect::new(Vec2::default(), extent))
    }

    /// The [`Rect`] of `cell` inside `frame` — like [`rect`](Self::rect),
    /// but the partition is anchored at `frame.min` (e.g. a board
    /// rectangle offset inside a surface).
    ///
    /// Both cell edges are anchored independently at `frame.min`
    /// (`min + k*cell_size`), so horizontally and vertically adjacent
    /// cells share bit-identical boundaries — relevant for consumers
    /// that assert disjointness of a produced field set.
    pub fn rect_within<U, T>(&self, cell: Cell, frame: Rect<U, T>) -> Rect<U, T>
    where
        T: Copy + Add<Output = T> + Sub<Output = T> + Div<Output = T> + Mul<Output = T> + From<u32>,
    {
        let size = self.cell_size(frame.size);
        let min = frame.min + Vec2::new(T::from(cell.col.0) * size.x, T::from(cell.row.0) * size.y);
        let max = frame.min + Vec2::new(T::from(cell.col.0 + 1) * size.x, T::from(cell.row.0 + 1) * size.y);
        Rect::new(min, max - min)
    }

    /// The cell containing `point` inside `frame` - the inverse of
    /// [`rect_within`](Self::rect_within). `None` when `point` lies
    /// outside the frame; a point exactly on the right or bottom edge
    /// maps to a column/row beyond the grid and yields `None` too, so
    /// the far edge is half-open and every point belongs to at most
    /// one cell.
    pub fn cell_at<U, T>(&self, point: Vec2<U, T>, frame: Rect<U, T>) -> Option<Cell>
    where
        T: Copy + PartialOrd + Add<Output = T> + Sub<Output = T> + Div<Output = T> + From<u32> + Into<f64>,
    {
        if !frame.contains(&point) {
            return None;
        }
        let size = self.cell_size(frame.size);
        let offset = point - frame.min;
        let cell = Cell::new(Col((offset.x / size.x).into() as u32), Row((offset.y / size.y).into() as u32));
        self.index(cell).map(|_| cell)
    }

    /// The linear row-major index of the cell containing `point` -
    /// [`cell_at`](Self::cell_at) resolved through [`index`](Self::index).
    pub fn index_at<U, T>(&self, point: Vec2<U, T>, frame: Rect<U, T>) -> Option<u32>
    where
        T: Copy + PartialOrd + Add<Output = T> + Sub<Output = T> + Div<Output = T> + From<u32> + Into<f64>,
    {
        self.cell_at(point, frame).and_then(|cell| self.index(cell))
    }
}

impl<U: Copy> Partition<U> for Grid {
    /// The first `count` row-major cells as corner rings - adjacent
    /// cells share bit-identical boundaries ([`Grid::rect_within`]
    /// anchors both edges at `bounds.min`).
    fn partition(&self, bounds: Rect<U>, count: usize) -> Vec<Polygon<U>> {
        (0..count.min(u32::MAX as usize) as u32)
            .filter_map(|index| self.cell(index))
            .map(|cell| Polygon::new(self.rect_within(cell, bounds).corners().into_iter().collect()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::Grid;
    use crate::Cell;
    use crate::Col;
    use crate::Partition;
    use crate::QuarterTurn;
    use crate::Rect;
    use crate::Row;
    use crate::Vec2;

    #[test]
    fn for_items_rounds_rows_up() {
        let grid = Grid::for_items(9, 4);
        assert_eq!(grid.cols(), 4);
        assert_eq!(grid.rows(), 3);
        assert_eq!(grid.capacity(), 12);
    }

    #[test]
    fn for_items_zero_items_keeps_one_row() {
        assert_eq!(Grid::for_items(0, 4).rows(), 1);
    }

    #[test]
    fn new_clamps_zero_dimensions() {
        let grid = Grid::new(0, 0);
        assert_eq!(grid.cols(), 1);
        assert_eq!(grid.rows(), 1);
    }

    #[test]
    fn cell_maps_row_major() {
        let grid = Grid::new(4, 3);
        assert_eq!(grid.cell(0), Some(Cell::new(Col(0), Row(0))));
        assert_eq!(grid.cell(5), Some(Cell::new(Col(1), Row(1))));
        assert_eq!(grid.cell(11), Some(Cell::new(Col(3), Row(2))));
        assert_eq!(grid.cell(12), None);
    }

    #[test]
    fn index_is_the_inverse_of_cell() {
        let grid = Grid::new(4, 3);
        for index in 0..grid.capacity() {
            let cell = grid.cell(index).expect("in range");
            assert_eq!(grid.index(cell), Some(index));
        }
        assert_eq!(grid.index(Cell::new(Col(4), Row(0))), None);
    }

    #[test]
    fn cell_size_divides_extent() {
        let grid = Grid::new(4, 3);
        assert_eq!(grid.cell_size(Vec2::<(), u32>::new(800, 600)), Vec2::new(200, 200));
        assert_eq!(Grid::new(8, 8).cell_size(Vec2::<(), f64>::new(80.0, 80.0)), Vec2::new(10.0, 10.0));
    }

    #[test]
    fn rect_places_cell_in_extent() {
        let grid = Grid::new(4, 3);
        let rect = grid.rect(Cell::new(Col(1), Row(1)), Vec2::<(), u32>::new(800, 600));
        assert_eq!(rect, Rect::new(Vec2::new(200, 200), Vec2::new(200, 200)));
    }

    #[test]
    fn rect_within_offsets_by_frame_origin() {
        let grid = Grid::new(8, 8);
        let frame = Rect::new(Vec2::<(), f64>::new(10.0, 20.0), Vec2::new(80.0, 80.0));
        let rect = grid.rect_within(Cell::new(Col(2), Row(1)), frame);
        assert_eq!(rect, Rect::new(Vec2::new(30.0, 30.0), Vec2::new(10.0, 10.0)));
    }

    #[test]
    fn adjacent_cells_share_bit_identical_boundaries() {
        // `frame.min + k*size` on both sides: neighbours must meet
        // exactly, not merely within an ulp.
        let grid = Grid::new(8, 8);
        let frame = Rect::new(Vec2::<(), f64>::new(12.5, 7.25), Vec2::new(83.0, 83.0));
        for index in 0..grid.capacity() {
            let cell = grid.cell(index).expect("in range");
            let rect = grid.rect_within(cell, frame);
            if cell.col.0 + 1 < grid.cols() {
                let east = grid.rect_within(Cell::new(Col(cell.col.0 + 1), cell.row), frame);
                assert_eq!(rect.right(), east.min.x);
            }
            if cell.row.0 + 1 < grid.rows() {
                let south = grid.rect_within(Cell::new(cell.col, Row(cell.row.0 + 1)), frame);
                assert_eq!(rect.bottom(), south.min.y);
            }
        }
    }

    #[test]
    fn cell_at_is_the_inverse_of_rect_within() {
        let grid = Grid::new(8, 8);
        let frame = Rect::new(Vec2::<(), f64>::new(10.0, 20.0), Vec2::new(80.0, 80.0));
        assert_eq!(grid.cell_at(Vec2::new(15.0, 25.0), frame), Some(Cell::new(Col(0), Row(0))));
        assert_eq!(grid.cell_at(Vec2::new(35.0, 55.0), frame), Some(Cell::new(Col(2), Row(3))));
        // Cell-internal point maps to the same cell whose rect covers it.
        let cell = grid.cell_at(Vec2::new(49.9, 79.9), frame).expect("inside");
        assert!(grid.rect_within(cell, frame).contains(&Vec2::new(49.9, 79.9)));
    }

    #[test]
    fn cell_at_rejects_outside_and_far_edge() {
        let grid = Grid::new(8, 8);
        let frame = Rect::new(Vec2::<(), f64>::new(0.0, 0.0), Vec2::new(80.0, 80.0));
        assert_eq!(grid.cell_at(Vec2::new(-0.5, 40.0), frame), None);
        // Half-open far edge: 80.0 is on the frame's right/bottom edge.
        assert_eq!(grid.cell_at(Vec2::new(80.0, 40.0), frame), None);
        assert_eq!(grid.cell_at(Vec2::new(40.0, 80.0), frame), None);
        assert_eq!(grid.index_at(Vec2::new(40.0, 40.0), frame), Some(4 * 8 + 4));
        assert_eq!(grid.index_at(Vec2::new(90.0, 40.0), frame), None);
    }

    #[test]
    fn rotated_transposes_on_quarter_turns() {
        let grid = Grid::new(4, 3);
        assert_eq!(grid.rotated(QuarterTurn::Deg90), Grid::new(3, 4));
        assert_eq!(grid.rotated(QuarterTurn::Deg270), Grid::new(3, 4));
        assert_eq!(grid.rotated(QuarterTurn::Deg180), grid);
        assert_eq!(grid.rotated(QuarterTurn::Deg0), grid);
    }

    #[test]
    fn partition_row_major_into_rect_rings() {
        let frame = Rect::new(Vec2::<()>::new(0.0, 0.0), Vec2::new(200.0, 100.0));
        let cells = Grid::new(4, 2).partition(frame, 8);
        assert_eq!(cells.len(), 8);
        assert_eq!(cells[0].0, vec![
            Vec2::<()>::new(0.0, 0.0),
            Vec2::new(50.0, 0.0),
            Vec2::new(50.0, 50.0),
            Vec2::new(0.0, 50.0),
        ]);
        assert_eq!(cells[4][0], Vec2::new(0.0, 50.0), "second row starts on the left");
    }

    #[test]
    fn partition_truncates_count_and_capacity_caps() {
        let frame = Rect::new(Vec2::<()>::new(0.0, 0.0), Vec2::new(200.0, 100.0));
        let grid = Grid::new(2, 2);
        assert_eq!(grid.partition(frame, 3).len(), 3, "truncates");
        assert_eq!(grid.partition(frame, 99).len(), 4, "grid capacity caps");
    }

    #[test]
    fn partition_adjacent_cells_share_identical_boundaries() {
        let frame = Rect::new(Vec2::<()>::new(0.0, 0.0), Vec2::new(200.0, 100.0));
        let cells = Grid::new(2, 1).partition(frame, 2);
        // Cell 0's right edge equals cell 1's left edge bit-for-bit.
        assert_eq!(cells[0][1].x, cells[1][0].x);
        assert_eq!(cells[0][2].x, cells[1][3].x);
    }
}

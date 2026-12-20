//! The [`TileCell`] content spec — one cell of a [`crate::ops::TileGrid`].

use crate::ops::TileIcon;
use crate::ops::TileText;

/// A cell's content inside a [`crate::ops::TileGrid`].
///
/// Slot anchors inside a cell are cell-relative — an anchor of `0.5`
/// is the cell's vertical middle, not the tile's.
#[derive(Clone, Copy)]
pub enum TileCell<'a> {
    /// An empty cell — reserves its slot in the grid.
    Empty,
    /// An icon centered in the cell.
    Icon(TileIcon<'a>),
    /// A text line centered in the cell.
    Text(TileText<'a>),
    /// An icon over a text line inside the cell — the cell-local
    /// miniature of [`crate::ops::StatusTile`].
    Stack {
        /// The cell's icon slot, centered horizontally.
        icon: TileIcon<'a>,
        /// The cell's text slot, baseline-anchored near the bottom.
        text: TileText<'a>,
    },
}

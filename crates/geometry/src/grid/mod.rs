//! A regular grid: `cols` × `rows` equal cells partitioning an extent.
//!
//! [`Grid`] itself is unit-free — it maps linear indices to [`Cell`]
//! positions (row-major, like `FieldIndex` on a chess board) and resolves
//! cells to [`Rect`](crate::Rect)s inside whatever `Vec2<U, T>` extent a
//! caller supplies. [`Col`]/[`Row`] are distinct newtypes so the two
//! cannot be swapped without a type error.

mod cell;
mod col;
#[allow(clippy::module_inception)]
mod grid;
mod row;
mod span_grid;

pub use cell::Cell;
pub use col::Col;
pub use grid::Grid;
pub use row::Row;
pub use span_grid::SpanGrid;

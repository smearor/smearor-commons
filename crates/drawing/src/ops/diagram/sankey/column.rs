//! The [`SankeyColumn`] newtype — a node's zero-based column index
//! wrapped so columns cannot be confused with node indices in
//! spec literals.

/// Zero-based column (left to right) a [`crate::SankeyNode`] lives
/// on — the diagram's stage axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SankeyColumn(usize);

impl SankeyColumn {
    /// A column index — `0` is the leftmost column.
    pub const fn new(column: usize) -> Self {
        Self(column)
    }

    /// The numeric column index.
    pub const fn as_usize(self) -> usize {
        self.0
    }
}

impl From<usize> for SankeyColumn {
    /// A bare index converts directly into a column.
    fn from(column: usize) -> Self {
        Self(column)
    }
}

impl From<SankeyColumn> for usize {
    /// Unwraps the numeric column index.
    fn from(column: SankeyColumn) -> Self {
        column.0
    }
}

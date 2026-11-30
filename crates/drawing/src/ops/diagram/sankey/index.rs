//! The [`SankeyNodeIndex`] newtype — an index into
//! [`crate::Sankey::nodes`] wrapped so node indices cannot be
//! confused with columns or pixel coordinates.

/// Index of a node inside [`crate::Sankey::nodes`] — edges bind
/// their endpoints by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SankeyNodeIndex(usize);

impl SankeyNodeIndex {
    /// A node index into `Sankey::nodes`.
    pub const fn new(index: usize) -> Self {
        Self(index)
    }

    /// The numeric node index.
    pub const fn as_usize(self) -> usize {
        self.0
    }
}

impl From<usize> for SankeyNodeIndex {
    /// A bare index converts directly into a node index.
    fn from(index: usize) -> Self {
        Self(index)
    }
}

impl From<SankeyNodeIndex> for usize {
    /// Unwraps the numeric node index.
    fn from(index: SankeyNodeIndex) -> Self {
        index.0
    }
}

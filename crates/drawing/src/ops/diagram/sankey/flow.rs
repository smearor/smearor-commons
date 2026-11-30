//! The [`SankeyFlow`] newtype — the magnitude a node or edge
//! carries, wrapped so flow values cannot be confused with pixels
//! or indices.

/// Flow magnitude of a [`crate::SankeyNode`] or
/// [`crate::SankeyEdge`] — the value a node's bar height and an
/// edge's ribbon thickness scale by. Unit-free: contacts, bytes,
/// watts — whatever the consumer counts.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct SankeyFlow(f64);

impl SankeyFlow {
    /// Zero flow — empty nodes and edges.
    pub const ZERO: Self = Self(0.0);

    /// A flow magnitude.
    pub const fn new(flow: f64) -> Self {
        Self(flow)
    }

    /// The numeric flow value.
    pub const fn as_f64(self) -> f64 {
        self.0
    }

    /// The flow value clamped at zero — layout never draws negative
    /// thickness.
    pub fn non_negative(self) -> f64 {
        self.0.max(0.0)
    }
}

impl From<f64> for SankeyFlow {
    /// A bare magnitude converts directly into a flow.
    fn from(flow: f64) -> Self {
        Self(flow)
    }
}

impl From<SankeyFlow> for f64 {
    /// Unwraps the numeric flow value.
    fn from(flow: SankeyFlow) -> Self {
        flow.0
    }
}

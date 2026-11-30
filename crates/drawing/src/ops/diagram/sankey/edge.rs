//! The [`SankeyEdge`] spec — one flow ribbon between two
//! [`crate::SankeyNode`]s.

use smearor_commons_color::Color;

use super::SankeyFlow;
use super::SankeyNodeIndex;

/// One flow edge of a [`crate::Sankey`] diagram: a ribbon between
/// `from` and `to` whose height is `value` scaled like the node
/// bars.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SankeyEdge {
    /// Source node index into `Sankey::nodes`.
    pub from: SankeyNodeIndex,
    /// Sink node index into `Sankey::nodes` — must sit in a later
    /// column than `from` or the edge is skipped.
    pub to: SankeyNodeIndex,
    /// Flow value — the ribbon's thickness share.
    pub value: SankeyFlow,
    /// Optional ribbon color — defaults to the source node's color.
    pub color: Option<Color<f64>>,
}

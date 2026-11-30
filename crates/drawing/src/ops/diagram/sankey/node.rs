//! The [`SankeyNode`] spec — one bar on a [`crate::Sankey`]
//! diagram's column edge.

use smearor_commons_color::Color;

use super::SankeyColumn;
use super::SankeyFlow;

/// A node of a [`crate::Sankey`] diagram: one bar on a column edge.
///
/// Nodes stack vertically inside `column` in `Sankey::nodes` order;
/// the bar's height is `value` scaled against the tallest column
/// total.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SankeyNode<'a> {
    /// Zero-based column (left to right) the node lives on.
    pub column: SankeyColumn,
    /// Flow value carried by the node — the bar's height share.
    pub value: SankeyFlow,
    /// Node bar color; edges default to their source node's color.
    pub color: Color<f64>,
    /// Optional label drawn beside the bar (`None` renders none).
    pub label: Option<&'a str>,
}

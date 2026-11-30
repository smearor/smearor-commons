//! The [`SankeyRibbon`] spec — the resolved geometry of one
//! [`crate::Sankey`] edge: its node anchors and pixel thickness.

use smearor_commons_geometry::Pixels;
use smearor_commons_geometry::Vec2;

/// A sankey edge resolved to pixels: the ribbon's top anchor on the
/// source node's right edge, the top anchor on the sink node's left
/// edge and its `value`-scaled thickness.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SankeyRibbon {
    /// Ribbon top anchor on the source node's right edge.
    pub source: Vec2<Pixels>,
    /// Ribbon top anchor on the sink node's left edge.
    pub sink: Vec2<Pixels>,
    /// Ribbon thickness (`value * flow_scale`).
    pub height: Pixels,
}
